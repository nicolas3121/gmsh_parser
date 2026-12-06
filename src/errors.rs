#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub kind: ParseErrorKind,
    pub byte_offset: usize,
    pub context: Option<&'static str>, // Optional hint without erasing `kind`!
}

pub(crate) type LocalParseResult<T> = std::result::Result<T, LocalParseError>;

#[derive(Debug, PartialEq)]
pub(crate) struct LocalParseError {
    pub kind: ParseErrorKind,
    pub local_byte_offset: u32,
    pub context: Option<&'static str>,
}

impl LocalParseError {
    #[inline]
    pub fn at(local_byte_offset: u32, kind: ParseErrorKind) -> Self {
        Self {
            kind,
            local_byte_offset,
            context: None,
        }
    }

    #[inline]
    pub fn with_context(
        local_byte_offset: u32,
        kind: ParseErrorKind,
        context: &'static str,
    ) -> Self {
        Self {
            kind,
            local_byte_offset,
            context: Some(context),
        }
    }

    #[inline]
    pub fn into_global(self, window_base: usize) -> ParseError {
        ParseError {
            kind: self.kind,
            byte_offset: window_base + self.local_byte_offset as usize,
            context: self.context,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ValueType {
    UnsignedInt,
    Int,
    Float,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Section {
    MeshFormat,
    Nodes,
    Elements,
    PhysicalNames,
    Entities,
    NodeData,
    ElementData,
    ElementNodeData,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseErrorKind {
    // File / Format level
    EmptyFile,
    UnsupportedVersion,      // e.g. version != 2.2 && version != 4.1
    UnsupportedBinaryFormat, // file-type == 1 when only ASCII is supported
    InvalidHeader,
    UnexpectedEof,

    // Section level
    InvalidSectionHeader(Section),
    IncompleteSection(Section),
    UnclosedSection(Section),
    CountMismatch {
        section: Section,
        expected: usize,
        actual: usize,
    },

    // Token / Entity level
    InvalidValue(ValueType),
    UnknownElementType(u32), // Storing the raw Gmsh element type ID makes debugging easy
    InvalidElementDefinition,
    InvalidNodeDefinition,
    InvalidParameter,

    NotImplemented(&'static str),
}
