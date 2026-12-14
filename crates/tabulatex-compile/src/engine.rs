use std::fmt::Arguments;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use serde::{Deserialize, Serialize};
use tectonic::config::PersistentConfig;
use tectonic::driver::{OutputFormat, PassSetting, ProcessingSessionBuilder};
use tectonic::status::{MessageKind, StatusBackend};
use thiserror::Error;

use crate::diagnostics::{parse_tex_log, CompileDiagnostic};

/// Options for compiling a Project's Main File.
#[derive(Debug, Clone)]
pub struct CompileOptions {
    pub project_root: PathBuf,
    pub main_file: PathBuf,
    /// Directory where compiled PDF output is written. Defaults to `<project_root>/.tabulatex-build`.
    pub output_dir: Option<PathBuf>,
    /// Directory where Tectonic caches downloaded TeX bundles/packages (app data dir).
    pub cache_dir: Option<PathBuf>,
}

/// Progress update emitted during Compile (including first-run package downloads).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompileProgress {
    pub stage: String,
    pub message: String,
    pub is_download: bool,
}

/// Result of a Compile run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompileResult {
    pub success: bool,
    pub pdf_path: Option<PathBuf>,
    pub diagnostics: Vec<CompileDiagnostic>,
    pub raw_log: String,
    pub duration_ms: u64,
}

#[derive(Debug, Error)]
pub enum CompileError {
    #[error("Main File does not exist: {0}")]
    MainFileNotFound(PathBuf),
    #[error("failed to create build directory {path}: {source}")]
    CreateDir {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Tectonic engine error: {0}")]
    Engine(String),
}

struct CapturingStatusBackend {
    log: Arc<Mutex<String>>,
    on_progress: Option<Arc<dyn Fn(CompileProgress) + Send + Sync>>,
}

impl CapturingStatusBackend {
    fn new(on_progress: Option<Arc<dyn Fn(CompileProgress) + Send + Sync>>) -> Self {
        Self {
            log: Arc::new(Mutex::new(String::new())),
            on_progress,
        }
    }

    fn take_log(&self) -> String {
        self.log
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    fn push_line(&self, line: &str) {
        if let Ok(mut guard) = self.log.lock() {
            guard.push_str(line);
            if !line.ends_with('\n') {
                guard.push('\n');
            }
        }
    }
}

impl StatusBackend for CapturingStatusBackend {
    fn report(&mut self, kind: MessageKind, args: Arguments, err: Option<&tectonic::Error>) {
        let prefix = match kind {
            MessageKind::Note => "note: ",
            MessageKind::Warning => "warning: ",
            MessageKind::Error => "error: ",
        };
        let mut msg = format!("{prefix}{args}");
        if let Some(e) = err {
            msg.push_str(&format!(": {e}"));
        }
        self.push_line(&msg);

        if let Some(cb) = &self.on_progress {
            let lower = msg.to_lowercase();
            let is_download = lower.contains("downloading")
                || lower.contains("fetching")
                || lower.contains("index")
                || lower.contains("bundle");
            let stage = if is_download {
                "downloading"
            } else {
                "compiling"
            };
            cb(CompileProgress {
                stage: stage.to_string(),
                message: msg,
                is_download,
            });
        }
    }

    fn report_error(&mut self, err: &tectonic::Error) {
        let msg = format!("error: {err}");
        self.push_line(&msg);
    }

    fn note_highlighted(&mut self, before: &str, highlighted: &str, after: &str) {
        let msg = format!("{before}{highlighted}{after}");
        self.push_line(&msg);
        if let Some(cb) = &self.on_progress {
            let lower = msg.to_lowercase();
            let is_download = lower.contains("downloading")
                || lower.contains("fetching")
                || lower.contains("bundle");
            cb(CompileProgress {
                stage: if is_download {
                    "downloading".to_string()
                } else {
                    "compiling".to_string()
                },
                message: msg,
                is_download,
            });
        }
    }

    fn dump_error_logs(&mut self, output: &[u8]) {
        let text = String::from_utf8_lossy(output);
        self.push_line(&text);
    }
}

/// Compile a Project's Main File to PDF using the bundled Tectonic engine.
pub fn compile_project(
    options: &CompileOptions,
    on_progress: Option<Arc<dyn Fn(CompileProgress) + Send + Sync>>,
) -> Result<CompileResult, CompileError> {
    let start = Instant::now();

    if !options.main_file.is_file() {
        return Err(CompileError::MainFileNotFound(options.main_file.clone()));
    }

    let output_dir = options
        .output_dir
        .clone()
        .unwrap_or_else(|| options.project_root.join(".tabulatex-build"));

    fs::create_dir_all(&output_dir).map_err(|source| CompileError::CreateDir {
        path: output_dir.clone(),
        source,
    })?;

    if let Some(cache_dir) = &options.cache_dir {
        fs::create_dir_all(cache_dir).map_err(|source| CompileError::CreateDir {
            path: cache_dir.clone(),
            source,
        })?;
        // Tectonic reads TECTONIC_CACHE_DIR when opening the default bundle cache.
        // Note: setting process env is safe here because Compile runs serialized via CompileCoordinator.
        std::env::set_var("TECTONIC_CACHE_DIR", cache_dir);
    }

    let mut status = CapturingStatusBackend::new(on_progress.clone());
    if let Some(cb) = &on_progress {
        cb(CompileProgress {
            stage: "preparing".to_string(),
            message: format!(
                "Preparing Compile for {}",
                options
                    .main_file
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("main.tex")
            ),
            is_download: false,
        });
    }

    let config = PersistentConfig::open(false)
        .map_err(|e| CompileError::Engine(format!("failed to open Tectonic config: {e}")))?;

    let bundle = config
        .default_bundle(false)
        .map_err(|e| CompileError::Engine(format!("failed to open Tectonic bundle: {e}")))?;

    let format_cache_path = config
        .format_cache_path()
        .map_err(|e| CompileError::Engine(format!("failed to resolve format cache: {e}")))?;

    let mut builder = ProcessingSessionBuilder::default();
    builder
        .bundle(bundle)
        .primary_input_path(&options.main_file)
        .tex_input_name(
            options
                .main_file
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("main.tex"),
        )
        .format_name("latex")
        .format_cache_path(format_cache_path)
        .output_format(OutputFormat::Pdf)
        .output_dir(&output_dir)
        .filesystem_root(&options.project_root)
        .pass(PassSetting::Default)
        .keep_logs(false)
        .keep_intermediates(false);

    let mut session = builder
        .create(&mut status)
        .map_err(|e| CompileError::Engine(format!("failed to initialize Tectonic session: {e}")))?;

    let run_result = session.run(&mut status);
    let raw_log = status.take_log();
    let default_file = options
        .main_file
        .strip_prefix(&options.project_root)
        .ok()
        .map(|p| p.to_string_lossy().replace('\\', "/"));
    let diagnostics = parse_tex_log(&raw_log, default_file.as_deref());

    let expected_pdf = expected_pdf_path(&output_dir, &options.main_file);
    let success = run_result.is_ok() && expected_pdf.is_file();

    Ok(CompileResult {
        success,
        pdf_path: if success { Some(expected_pdf) } else { None },
        diagnostics,
        raw_log,
        duration_ms: start.elapsed().as_millis() as u64,
    })
}

fn expected_pdf_path(output_dir: &Path, main_file: &Path) -> PathBuf {
    let stem = main_file
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("main");
    output_dir.join(format!("{stem}.pdf"))
}
