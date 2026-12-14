use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::format_profile::FormatProfile;
use crate::metadata::ProjectMetadata;

/// Template choice offered in the New Project wizard (Issue #33).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectTemplateKind {
    Blank,
    Proposal,
    Skripsi,
}

/// Request payload for creating a new Project from the wizard.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProjectRequest {
    pub parent_dir: PathBuf,
    pub folder_name: String,
    pub kind: ProjectTemplateKind,
    pub include_bib: bool,
    pub include_figures: bool,
    pub metadata: ProjectMetadata,
    pub format: FormatProfile,
}

/// Summary shown before promoting a Proposal to a Skripsi (Issue #37).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromotePreview {
    pub can_promote: bool,
    pub reason: Option<String>,
    pub changes: Vec<String>,
}

/// Preview tree lines shown in the New Project wizard before creating files.
pub fn preview_project_layout(
    kind: ProjectTemplateKind,
    include_bib: bool,
    include_figures: bool,
) -> Vec<String> {
    match kind {
        ProjectTemplateKind::Blank => {
            let mut lines = vec!["main.tex".to_string()];
            if include_bib {
                lines.push("references.bib".to_string());
            }
            if include_figures {
                lines.push("figures/".to_string());
            }
            lines
        }
        ProjectTemplateKind::Proposal => vec![
            "main.tex",
            "metadata.tex",
            "references.bib",
            "style/format.sty",
            "front/cover.tex",
            "front/judul-dalam.tex",
            "front/pengesahan.tex",
            "front/abstrak.tex",
            "front/kata-pengantar.tex",
            "front/daftar.tex",
            "chapters/bab1-pendahuluan.tex",
            "chapters/bab2-tinjauan-pustaka.tex",
            "chapters/bab3-metodologi.tex",
            "back/daftar-pustaka.tex",
            "back/jadwal-penelitian.tex",
            "figures/shared/",
            "notes/bimbingan.md",
            "notes/revisi.md",
            "notes/todo.md",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
        ProjectTemplateKind::Skripsi => vec![
            "main.tex",
            "metadata.tex",
            "references.bib",
            "style/format.sty",
            "front/cover.tex",
            "front/judul-dalam.tex",
            "front/pengesahan.tex",
            "front/pernyataan.tex",
            "front/abstrak.tex",
            "front/abstract.tex",
            "front/kata-pengantar.tex",
            "front/daftar.tex",
            "chapters/bab1-pendahuluan.tex",
            "chapters/bab2-tinjauan-pustaka.tex",
            "chapters/bab3-metodologi.tex",
            "chapters/bab4-hasil-pembahasan.tex",
            "chapters/bab5-penutup.tex",
            "back/daftar-pustaka.tex",
            "back/lampiran/lampiran-a.tex",
            "back/lampiran/lampiran-b.tex",
            "figures/shared/",
            "notes/bimbingan.md",
            "notes/revisi.md",
            "notes/todo.md",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
    }
}

/// Create a new Project on disk. Refuses to overwrite a non-empty folder (Issue #33).
pub fn create_project(req: &CreateProjectRequest) -> Result<PathBuf, String> {
    let clean_name = req.folder_name.trim();
    if clean_name.is_empty() || clean_name.contains('/') || clean_name.contains('\\') {
        return Err("Folder name must be a valid single directory name.".to_string());
    }

    let target = req.parent_dir.join(clean_name);
    if target.exists() {
        let mut entries = fs::read_dir(&target).map_err(|e| e.to_string())?;
        if entries.next().is_some() {
            return Err(format!(
                "Target folder '{}' is not empty. Choose an empty or new folder.",
                target.display()
            ));
        }
    } else {
        fs::create_dir_all(&target).map_err(|e| e.to_string())?;
    }

    match req.kind {
        ProjectTemplateKind::Blank => create_blank(&target, req)?,
        ProjectTemplateKind::Proposal => create_thesis(&target, req, false)?,
        ProjectTemplateKind::Skripsi => create_thesis(&target, req, true)?,
    }

    Ok(target)
}

/// Import a university `.cls` or `.tex` Template into a new Project (Issue #39).
pub fn import_university_template(
    source_dir: &Path,
    target_dir: &Path,
    metadata: &ProjectMetadata,
) -> Result<PathBuf, String> {
    if !source_dir.is_dir() {
        return Err(format!(
            "Template source folder does not exist: {}",
            source_dir.display()
        ));
    }
    if target_dir.exists() {
        let mut entries = fs::read_dir(target_dir).map_err(|e| e.to_string())?;
        if entries.next().is_some() {
            return Err("Target folder is not empty.".to_string());
        }
    }
    fs::create_dir_all(target_dir.join("style")).map_err(|e| e.to_string())?;
    fs::create_dir_all(target_dir.join("notes")).map_err(|e| e.to_string())?;

    for entry in walkdir::WalkDir::new(source_dir)
        .into_iter()
        .filter_map(Result::ok)
    {
        let path = entry.path();
        if path.is_dir() {
            continue;
        }
        let Ok(rel) = path.strip_prefix(source_dir) else {
            continue;
        };
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let dest = if matches!(ext, "cls" | "sty") && rel.components().count() == 1 {
            // Keep a copy in both root (for class lookup) and style/ (for Project Layout)
            let style_dst = target_dir.join("style").join(rel);
            let _ = fs::copy(path, style_dst);
            target_dir.join(rel)
        } else {
            target_dir.join(rel)
        };
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::copy(path, dest).map_err(|e| e.to_string())?;
    }

    if !target_dir.join("metadata.tex").exists() {
        metadata
            .save_to_project(target_dir)
            .map_err(|e| e.to_string())?;
    }
    write_starter_notes(target_dir).map_err(|e| e.to_string())?;

    Ok(target_dir.to_path_buf())
}

/// Preview what promoting a Proposal to a Skripsi will change (Issue #37).
pub fn preview_promote_proposal(project_root: &Path) -> PromotePreview {
    let main_path = project_root.join("main.tex");
    let Ok(main_content) = fs::read_to_string(&main_path) else {
        return PromotePreview {
            can_promote: false,
            reason: Some("main.tex not found in this Project.".to_string()),
            changes: vec![],
        };
    };

    if project_root
        .join("chapters/bab4-hasil-pembahasan.tex")
        .exists()
        && project_root.join("chapters/bab5-penutup.tex").exists()
    {
        return PromotePreview {
            can_promote: false,
            reason: Some("This Project already has BAB IV and BAB V.".to_string()),
            changes: vec![],
        };
    }

    let mut changes = Vec::new();
    if !project_root
        .join("chapters/bab4-hasil-pembahasan.tex")
        .exists()
    {
        changes
            .push("Add chapters/bab4-hasil-pembahasan.tex and \\include in main.tex".to_string());
    }
    if !project_root.join("chapters/bab5-penutup.tex").exists() {
        changes.push("Add chapters/bab5-penutup.tex and \\include in main.tex".to_string());
    }
    if project_root.join("back/jadwal-penelitian.tex").exists() {
        changes.push(
            "Move back/jadwal-penelitian.tex to back/lampiran/jadwal-penelitian.tex".to_string(),
        );
    }
    if let Some(meta) = ProjectMetadata::load_from_project(project_root) {
        if meta.doc_type.to_lowercase().contains("proposal") {
            changes.push(
                "Update cover wording in metadata.tex from Proposal Skripsi to Skripsi".to_string(),
            );
        }
    } else if main_content.contains("Proposal Skripsi") {
        changes.push("Update cover wording from Proposal Skripsi to Skripsi".to_string());
    }

    PromotePreview {
        can_promote: !changes.is_empty(),
        reason: if changes.is_empty() {
            Some("Nothing to promote.".to_string())
        } else {
            None
        },
        changes,
    }
}

/// Promote a Proposal Project to a Skripsi without altering any text the student wrote (Issue #37).
pub fn promote_proposal_to_skripsi(project_root: &Path) -> Result<Vec<String>, String> {
    let preview = preview_promote_proposal(project_root);
    if !preview.can_promote {
        return Err(preview
            .reason
            .unwrap_or_else(|| "Project cannot be promoted.".to_string()));
    }

    fs::create_dir_all(project_root.join("chapters")).map_err(|e| e.to_string())?;
    fs::create_dir_all(project_root.join("figures/bab4")).map_err(|e| e.to_string())?;

    let bab4 = project_root.join("chapters/bab4-hasil-pembahasan.tex");
    if !bab4.exists() {
        write_rel(
            project_root,
            "chapters/bab4-hasil-pembahasan.tex",
            BAB4_TEMPLATE,
        )
        .map_err(|e| e.to_string())?;
    }

    let bab5 = project_root.join("chapters/bab5-penutup.tex");
    if !bab5.exists() {
        write_rel(project_root, "chapters/bab5-penutup.tex", BAB5_TEMPLATE)
            .map_err(|e| e.to_string())?;
    }

    // Move schedule to appendices if present
    let old_schedule = project_root.join("back/jadwal-penelitian.tex");
    let moved_schedule = if old_schedule.exists() {
        let lampiran_dir = project_root.join("back/lampiran");
        fs::create_dir_all(&lampiran_dir).map_err(|e| e.to_string())?;
        let new_schedule = lampiran_dir.join("jadwal-penelitian.tex");
        fs::rename(&old_schedule, &new_schedule).map_err(|e| e.to_string())?;
        true
    } else {
        false
    };

    // Minimal-diff update to main.tex
    let main_path = project_root.join("main.tex");
    let mut main_src = fs::read_to_string(&main_path).map_err(|e| e.to_string())?;
    if !main_src.contains("chapters/bab4-hasil-pembahasan") {
        let insertion =
            "\\include{chapters/bab4-hasil-pembahasan}\n\\include{chapters/bab5-penutup}\n";
        if let Some(pos) = main_src.find("\\backmatter") {
            main_src.insert_str(pos, &format!("{insertion}\n"));
        } else if let Some(pos) = main_src.find("\\end{document}") {
            main_src.insert_str(pos, insertion);
        }
    }
    if moved_schedule {
        main_src = main_src.replace(
            "\\include{back/jadwal-penelitian}",
            "\\appendix\n\\include{back/lampiran/jadwal-penelitian}",
        );
    }
    fs::write(&main_path, main_src).map_err(|e| e.to_string())?;

    // Minimal-diff update to metadata.tex doc_type
    if let Some(mut meta) = ProjectMetadata::load_from_project(project_root) {
        if meta.doc_type.to_lowercase().contains("proposal") {
            meta.doc_type = "Skripsi".to_string();
            meta.save_to_project(project_root)
                .map_err(|e| e.to_string())?;
        }
    }

    Ok(preview.changes)
}

fn create_blank(target: &Path, req: &CreateProjectRequest) -> Result<(), String> {
    let bib_snippet = if req.include_bib {
        "\n\\bibliographystyle{plain}\n\\bibliography{references}\n"
    } else {
        ""
    };
    let main_tex = format!(
        "\\documentclass[12pt,a4paper]{{article}}\n\\usepackage[margin=2.5cm]{{geometry}}\n\\usepackage{{amsmath,amssymb}}\n\\begin{{document}}\n\n\\section{{Introduction}}\nStart writing your document here.\n{bib_snippet}\\end{{document}}\n"
    );
    write_rel(target, "main.tex", &main_tex).map_err(|e| e.to_string())?;
    if req.include_bib {
        write_rel(target, "references.bib", SAMPLE_BIB).map_err(|e| e.to_string())?;
    }
    if req.include_figures {
        fs::create_dir_all(target.join("figures")).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn create_thesis(
    target: &Path,
    req: &CreateProjectRequest,
    is_skripsi: bool,
) -> Result<(), String> {
    let mut meta = req.metadata.clone();
    meta.doc_type = if is_skripsi {
        "Skripsi".to_string()
    } else {
        "Proposal Skripsi".to_string()
    };

    meta.save_to_project(target).map_err(|e| e.to_string())?;
    req.format
        .save_to_project(target)
        .map_err(|e| e.to_string())?;
    write_rel(target, "references.bib", SAMPLE_BIB).map_err(|e| e.to_string())?;
    write_rel(target, ".gitignore", PROJECT_GITIGNORE).map_err(|e| e.to_string())?;
    write_rel(
        target,
        ".tabulatex/project.toml",
        "# Optional tabulatex Project settings\nexclude = []\n",
    )
    .map_err(|e| e.to_string())?;

    // Front Matter
    write_rel(target, "front/cover.tex", FRONT_COVER).map_err(|e| e.to_string())?;
    write_rel(target, "front/judul-dalam.tex", FRONT_JUDUL_DALAM).map_err(|e| e.to_string())?;
    write_rel(target, "front/pengesahan.tex", FRONT_PENGESAHAN).map_err(|e| e.to_string())?;
    write_rel(target, "front/abstrak.tex", FRONT_ABSTRAK).map_err(|e| e.to_string())?;
    write_rel(target, "front/kata-pengantar.tex", FRONT_KATA_PENGANTAR)
        .map_err(|e| e.to_string())?;
    write_rel(target, "front/daftar.tex", FRONT_DAFTAR).map_err(|e| e.to_string())?;

    // Chapters I-III
    write_rel(target, "chapters/bab1-pendahuluan.tex", BAB1_TEMPLATE).map_err(|e| e.to_string())?;
    write_rel(target, "chapters/bab2-tinjauan-pustaka.tex", BAB2_TEMPLATE)
        .map_err(|e| e.to_string())?;
    write_rel(target, "chapters/bab3-metodologi.tex", BAB3_TEMPLATE).map_err(|e| e.to_string())?;

    // Back Matter & Skripsi-only files
    write_rel(target, "back/daftar-pustaka.tex", BACK_PUSTAKA).map_err(|e| e.to_string())?;

    let main_tex = if is_skripsi {
        write_rel(target, "front/pernyataan.tex", FRONT_PERNYATAAN).map_err(|e| e.to_string())?;
        write_rel(target, "front/abstract.tex", FRONT_ABSTRACT_EN).map_err(|e| e.to_string())?;
        write_rel(target, "chapters/bab4-hasil-pembahasan.tex", BAB4_TEMPLATE)
            .map_err(|e| e.to_string())?;
        write_rel(target, "chapters/bab5-penutup.tex", BAB5_TEMPLATE).map_err(|e| e.to_string())?;
        write_rel(target, "back/lampiran/lampiran-a.tex", LAMPIRAN_A).map_err(|e| e.to_string())?;
        write_rel(target, "back/lampiran/lampiran-b.tex", LAMPIRAN_B).map_err(|e| e.to_string())?;
        MAIN_SKRIPSI_TEX
    } else {
        write_rel(target, "back/jadwal-penelitian.tex", BACK_JADWAL).map_err(|e| e.to_string())?;
        MAIN_PROPOSAL_TEX
    };
    write_rel(target, "main.tex", main_tex).map_err(|e| e.to_string())?;

    // Figure directories & Notes
    for dir in [
        "figures/shared",
        "figures/bab1",
        "figures/bab2",
        "figures/bab3",
        "figures/bab4",
        "figures/lampiran",
    ] {
        fs::create_dir_all(target.join(dir)).map_err(|e| e.to_string())?;
    }
    write_starter_notes(target).map_err(|e| e.to_string())?;

    Ok(())
}

fn write_starter_notes(target: &Path) -> std::io::Result<()> {
    write_rel(
        target,
        "notes/bimbingan.md",
        "# Catatan Bimbingan\n\n- **Tanggal**: -\n- **Pembimbing**: -\n- **Masukan**: Susun rumusan masalah lebih spesifik.\n",
    )?;
    write_rel(
        target,
        "notes/revisi.md",
        "# Daftar Revisi\n\n- [ ] Periksa konsistensi sitasi pada BAB II\n- [ ] Lengkapi diagram alur penelitian pada BAB III\n",
    )?;
    write_rel(
        target,
        "notes/todo.md",
        "# To-Do\n\n- [ ] Lengkapi metadata di `metadata.tex`\n- [ ] Tambahkan referensi utama ke `references.bib`\n",
    )?;
    Ok(())
}

fn write_rel(base: &Path, rel: &str, content: &str) -> std::io::Result<()> {
    let full = base.join(rel);
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(full, content)
}

const PROJECT_GITIGNORE: &str = "build/\n.tabulatex-build/\n*.aux\n*.log\n*.out\n*.toc\n*.lof\n*.lot\n*.bbl\n*.blg\n*.synctex.gz\n";

const SAMPLE_BIB: &str = r#"@book{knuth1984,
  author    = {Donald E. Knuth},
  title     = {The {\TeX}book},
  publisher = {Addison-Wesley},
  address   = {Reading, Massachusetts},
  year      = {1984}
}

@book{lamport1994,
  author    = {Leslie Lamport},
  title     = {{\LaTeX}: A Document Preparation System},
  edition   = {2nd},
  publisher = {Addison-Wesley},
  address   = {Reading, Massachusetts},
  year      = {1994}
}
"#;

const MAIN_SKRIPSI_TEX: &str = r#"\documentclass[12pt,a4paper,oneside]{book}

\usepackage{style/format}
\input{metadata}

\begin{document}

\frontmatter
\input{front/cover}
\input{front/judul-dalam}
\input{front/pengesahan}
\input{front/pernyataan}
\input{front/abstrak}
\input{front/abstract}
\input{front/kata-pengantar}
\input{front/daftar}

\mainmatter
\include{chapters/bab1-pendahuluan}
\include{chapters/bab2-tinjauan-pustaka}
\include{chapters/bab3-metodologi}
\include{chapters/bab4-hasil-pembahasan}
\include{chapters/bab5-penutup}

\backmatter
\include{back/daftar-pustaka}
\appendix
\include{back/lampiran/lampiran-a}
\include{back/lampiran/lampiran-b}

\end{document}
"#;

const MAIN_PROPOSAL_TEX: &str = r#"\documentclass[12pt,a4paper,oneside]{book}

\usepackage{style/format}
\input{metadata}

\begin{document}

\frontmatter
\input{front/cover}
\input{front/judul-dalam}
\input{front/pengesahan}
\input{front/abstrak}
\input{front/kata-pengantar}
\input{front/daftar}

\mainmatter
\include{chapters/bab1-pendahuluan}
\include{chapters/bab2-tinjauan-pustaka}
\include{chapters/bab3-metodologi}

\backmatter
\include{back/daftar-pustaka}
\include{back/jadwal-penelitian}

\end{document}
"#;

const FRONT_COVER: &str = r#"\begin{titlepage}
  \begin{singlespace}
  \centering
  \vspace*{0.8cm}
  {\large\bfseries \MakeUppercase{\jenisdokumen} \par}
  \vspace{1.2cm}
  {\Large\bfseries \MakeUppercase{\judul} \par}
  \vfill
  Disusun oleh: \\[0.5cm]
  {\large\bfseries \penulis \par}
  {\normalsize NIM. \nim \par}
  \vfill
  {\bfseries
    PROGRAM STUDI \MakeUppercase{\prodi} \\
    \MakeUppercase{\fakultas} \\
    \MakeUppercase{\universitas} \\
    \kota, \tahun
  }
  \end{singlespace}
\end{titlepage}
"#;

const FRONT_JUDUL_DALAM: &str = r#"\begin{titlepage}
  \begin{singlespace}
  \centering
  \vspace*{0.8cm}
  {\Large\bfseries \MakeUppercase{\judul} \par}
  \vspace{1cm}
  \textit{Diajukan untuk memenuhi sebagian persyaratan pada Program Studi \prodi}
  \vfill
  {\large\bfseries \penulis \par}
  {\normalsize NIM. \nim \par}
  \vfill
  {\bfseries
    \MakeUppercase{\fakultas} \\
    \MakeUppercase{\universitas} \\
    \tahun
  }
  \end{singlespace}
\end{titlepage}
"#;

const FRONT_PENGESAHAN: &str = r#"\chapter*{Lembar Pengesahan}
\addcontentsline{toc}{chapter}{Lembar Pengesahan}

\begin{singlespace}
\begin{center}
  {\bfseries \judul}
\end{center}
\vspace{0.8cm}
\noindent
Dokumen ini telah diperiksa dan disetujui oleh dosen pembimbing di \kota{} pada tahun \tahun.

\vspace{2cm}
\noindent
\begin{tabular}{@{}p{0.46\textwidth}p{0.46\textwidth}@{}}
  Pembimbing I, & Pembimbing II, \\[2cm]
  \textbf{\pembimbingsatu} & \textbf{\pembimbingdua}
\end{tabular}
\end{singlespace}
"#;

const FRONT_PERNYATAAN: &str = r#"\chapter*{Pernyataan Orisinalitas}
\addcontentsline{toc}{chapter}{Pernyataan Orisinalitas}

Saya yang bertanda tangan di bawah ini, \textbf{\penulis} (NIM \nim), menyatakan bahwa karya ilmiah berjudul \textit{\judul} merupakan hasil karya saya sendiri dan bukan merupakan plagiarisme dari karya pihak lain.
"#;

const FRONT_ABSTRAK: &str = r#"\chapter*{Abstrak}
\addcontentsline{toc}{chapter}{Abstrak}

\begin{singlespace}
Ringkasan singkat mengenai latar belakang, metode, dan hasil utama penelitian ditulis dalam satu paragraf padat maksimal satu halaman.

\vspace{0.6cm}
\noindent\textbf{Kata kunci:} \LaTeX{}, skripsi, metodologi.
\end{singlespace}
"#;

const FRONT_ABSTRACT_EN: &str = r#"\chapter*{Abstract}
\addcontentsline{toc}{chapter}{Abstract}

\begin{singlespace}
\textit{A concise summary of the research background, methodology, and key findings written in a single page.}

\vspace{0.6cm}
\noindent\textbf{Keywords:} \LaTeX{}, thesis, methodology.
\end{singlespace}
"#;

const FRONT_KATA_PENGANTAR: &str = r#"\chapter*{Kata Pengantar}
\addcontentsline{toc}{chapter}{Kata Pengantar}

Puji syukur penulis panjatkan ke hadirat Tuhan Yang Maha Esa atas terselesaikannya karya ilmiah ini. Terima kasih kepada \pembimbingsatu{} dan \pembimbingdua{} atas bimbingan yang diberikan.
"#;

const FRONT_DAFTAR: &str = r#"\begin{singlespace}
\tableofcontents
\clearpage
\listoffigures
\clearpage
\listoftables
\end{singlespace}
"#;

const BAB1_TEMPLATE: &str = r#"\chapter{Pendahuluan}
\label{chap:bab1}

\section{Latar Belakang}
\label{sec:bab1-latar-belakang}

Penulisan dokumen akademik memerlukan konsistensi format dan sitasi \cite{lamport1994}.

\section{Rumusan Masalah}
\label{sec:bab1-rumusan-masalah}

\begin{enumerate}[noitemsep]
  \item Bagaimana merancang sistem yang menyelesaikan masalah utama penelitian?
  \item Bagaimana mengevaluasi kinerja sistem secara terukur?
\end{enumerate}

\section{Tujuan Penelitian}

Tujuan penelitian ini adalah membangun dan mengevaluasi solusi yang dirumuskan pada Bagian~\ref{sec:bab1-rumusan-masalah}.
"#;

const BAB2_TEMPLATE: &str = r#"\chapter{Tinjauan Pustaka}
\label{chap:bab2}

\section{Penelitian Terdahulu}
\label{sec:bab2-penelitian-terdahulu}

Tabel~\ref{tab:bab2-penelitian-terdahulu} merangkum rujukan utama yang mendasari penelitian ini.

\begin{table}[htbp]
  \centering
  \caption{Ringkasan penelitian terdahulu}
  \label{tab:bab2-penelitian-terdahulu}
  \begin{singlespace}
  \begin{tabular}{@{}lll@{}}
    \toprule
    \textbf{Peneliti} & \textbf{Fokus} & \textbf{Temuan Utama} \\
    \midrule
    Knuth \cite{knuth1984} & Mesin penataan huruf & Tipografi matematis presisi \\
    Lamport \cite{lamport1994} & Penulisan terstruktur & Pemisahan isi dan gaya \\
    \bottomrule
  \end{tabular}
  \end{singlespace}
\end{table}

\section{Landasan Teori}

Uraikan teori dasar yang digunakan untuk mendukung perancangan pada Bab~\ref{chap:bab3}.
"#;

const BAB3_TEMPLATE: &str = r#"\chapter{Metodologi Penelitian}
\label{chap:bab3}

\section{Desain dan Tahapan Penelitian}

Tahapan penelitian disusun secara iteratif mulai dari pengumpulan data, perancangan, implementasi, hingga evaluasi.

\section{Model Evaluasi}

Kinerja sistem dievaluasi menggunakan galat kuadrat rata-rata pada Persamaan~\eqref{eq:bab3-mse}:

\begin{equation}
  \label{eq:bab3-mse}
  \mathrm{MSE} = \frac{1}{n} \sum_{i=1}^{n} (y_i - \hat{y}_i)^2
\end{equation}
"#;

const BAB4_TEMPLATE: &str = r#"\chapter{Hasil dan Pembahasan}
\label{chap:bab4}

\section{Hasil Pengujian}

Berdasarkan metode yang diuraikan pada Bab~\ref{chap:bab3} dan Persamaan~\eqref{eq:bab3-mse}, hasil pengujian menunjukkan peningkatan konsistensi dokumen.

\section{Pembahasan}

Hasil penelitian ini selaras dengan studi terdahulu pada Tabel~\ref{tab:bab2-penelitian-terdahulu}.
"#;

const BAB5_TEMPLATE: &str = r#"\chapter{Penutup}
\label{chap:bab5}

\section{Kesimpulan}

Penelitian ini berhasil menjawab rumusan masalah pada Bagian~\ref{sec:bab1-rumusan-masalah}.

\section{Saran}

Pengembangan selanjutnya dapat memperluas pengujian pada lebih banyak studi kasus.
"#;

const BACK_PUSTAKA: &str = r#"\tabulatexPrintBibliography
"#;

const BACK_JADWAL: &str = r#"\chapter*{Jadwal Penelitian}
\addcontentsline{toc}{chapter}{Jadwal Penelitian}

\begin{table}[htbp]
  \centering
  \caption{Rencana jadwal pelaksanaan penelitian}
  \label{tab:jadwal-penelitian}
  \begin{singlespace}
  \begin{tabular}{@{}lcccc@{}}
    \toprule
    \textbf{Kegiatan} & \textbf{Bulan 1} & \textbf{Bulan 2} & \textbf{Bulan 3} & \textbf{Bulan 4} \\
    \midrule
    Studi literatur & $\checkmark$ & $\checkmark$ & & \\
    Implementasi & & $\checkmark$ & $\checkmark$ & \\
    Pengujian \& penulisan & & & $\checkmark$ & $\checkmark$ \\
    \bottomrule
  \end{tabular}
  \end{singlespace}
\end{table}
"#;

const LAMPIRAN_A: &str = r#"\chapter{Instrumen Penelitian}
\label{app:lampiran-a}

Lampiran ini memuat kuesioner atau instrumen pendukung penelitian.
"#;

const LAMPIRAN_B: &str = r#"\chapter{Cuplikan Kode Program}
\label{app:lampiran-b}

Lampiran ini memuat cuplikan kode program penting yang digunakan pada eksperimen.
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn creates_proposal_and_promotes_to_skripsi() {
        let dir = TempDir::new().unwrap();
        let req = CreateProjectRequest {
            parent_dir: dir.path().to_path_buf(),
            folder_name: "proposal-andi".to_string(),
            kind: ProjectTemplateKind::Proposal,
            include_bib: true,
            include_figures: true,
            metadata: ProjectMetadata::default(),
            format: FormatProfile::default(),
        };

        let created = create_project(&req).unwrap();
        assert!(created.join("main.tex").is_file());
        assert!(created.join("style/format.sty").is_file());
        assert!(created.join("notes/bimbingan.md").is_file());
        assert!(created.join("back/jadwal-penelitian.tex").is_file());
        assert!(!created.join("chapters/bab4-hasil-pembahasan.tex").exists());

        // Refuses to overwrite non-empty folder
        assert!(create_project(&req).is_err());

        // Preview and promote Proposal -> Skripsi
        let preview = preview_promote_proposal(&created);
        assert!(preview.can_promote);
        assert!(preview.changes.len() >= 3);

        promote_proposal_to_skripsi(&created).unwrap();
        assert!(created.join("chapters/bab4-hasil-pembahasan.tex").is_file());
        assert!(created.join("chapters/bab5-penutup.tex").is_file());
        assert!(created
            .join("back/lampiran/jadwal-penelitian.tex")
            .is_file());
        let meta = ProjectMetadata::load_from_project(&created).unwrap();
        assert_eq!(meta.doc_type, "Skripsi");
    }
}
