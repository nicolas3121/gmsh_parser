mod element_data_section;
mod element_node_data_section;
mod elements_section;
mod entities_section;
mod mesh_format_section;
mod node_data_section;
mod nodes_section;
mod physical_names_section;
mod unknown_section;
use crate::mesh::MeshFormat;

#[derive(Debug, PartialEq)]
struct Parser {
    state: SectionState,
}

#[derive(Debug, PartialEq)]
pub enum StepOutcome {
    /// Ran out of tokens in the current window; resume this section on the next window.
    NeedMoreTokens,
    /// Consumed the closing `$End...` tag; return to `SeekSection`.
    SectionComplete,
}

#[derive(Debug, PartialEq)]
pub enum SectionState {
    SeekSection,
    ElementData,
    ElementNodeData,
    Elements,
    Entities,
    Header,
    NodeData,
    Nodes,
    PhysicalNames,
    Unknown,
}
