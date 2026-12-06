#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MshParseError {
    pub kind: MshParseErrorKind,
    pub byte_offset: usize,
    pub context: Option<&'static str>, // Optional hint without erasing `kind`!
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
pub enum MshParseErrorKind {
    // File / Format level
    EmptyFile,
    UnsupportedVersion,      // e.g. version != 2.2 && version != 4.1
    UnsupportedBinaryFormat, // file-type == 1 when only ASCII is supported
    InvalidHeader,
    UnexpectedEof,

    // Section level
    InvalidSectionHeader(Section),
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
