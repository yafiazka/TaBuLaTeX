use serde::{Deserialize, Serialize};

/// Byte span in a `.tex` source file (UTF-8 byte offsets `[start, end)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub const fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    pub const fn len(&self) -> usize {
        self.end.saturating_sub(self.start)
    }

    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Top-level block node parsed from a Section File.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockNode {
    pub id: String,
    pub span: Span,
    pub line: u32,
    pub kind: BlockKind,
}

/// Typed Visual Mode block kinds + RawBlock fallback (GLOSSARY: Visual Mode, Raw Block).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BlockKind {
    Heading {
        /// 0 = chapter, 1 = section, 2 = subsection, 3 = subsubsection
        level: u8,
        starred: bool,
        title: String,
        label: Option<String>,
    },
    Paragraph {
        /// Raw inline LaTeX inside the paragraph (supports \textbf, \textit, $...$, \cite, \ref, \footnote).
        latex: String,
    },
    List {
        ordered: bool,
        items: Vec<String>,
    },
    DisplayMath {
        env: String,
        latex: String,
        label: Option<String>,
    },
    Figure {
        image_path: String,
        width: Option<String>,
        caption: String,
        label: Option<String>,
        raw: String,
    },
    Table {
        caption: String,
        label: Option<String>,
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
        raw: String,
    },
    RawBlock {
        latex: String,
    },
}

/// A parsed Section File document holding its ordered span-preserving blocks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TexDocument {
    pub blocks: Vec<BlockNode>,
}
