use crate::errors::LocalParseError;
use crate::errors::ParseErrorKind;
use crate::errors::Section;

#[derive(Debug, PartialEq)]
pub struct MeshFormat {
    pub version: f64,
    pub is_binary: bool,
    pub data_size: usize,
    pub little_endian: Option<bool>,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Node {
    x: f64,
    y: f64,
    z: f64,
}

#[derive(Debug, PartialEq, Clone)]
pub struct NodeBlock {
    entity_dim: i32,
    entity_tag: i32,
    parametric: bool,
    num_nodes_in_block: usize,
    node_tags: Vec<usize>,
    nodes: Vec<Node>,
    parametric_nodes: Option<Vec<Node>>,
}

#[derive(Debug, PartialEq, Hash, Clone, Copy)]
pub enum ElementType {
    Lin2 = 1,
    Tri3 = 2,
    Qua4 = 3,
    Tet4 = 4,
    Hex8 = 5,
    Lin3 = 8,
    Tri6 = 9,
    Qua10 = 10,
    Tet10 = 11,
    Hex27 = 12,
}

impl ElementType {
    fn num_nodes(&self) -> usize {
        match self {
            ElementType::Lin2 => 2,
            ElementType::Tri3 => 3,
            ElementType::Qua4 => 4,
            ElementType::Tet4 => 4,
            ElementType::Hex8 => 8,
            ElementType::Lin3 => 3,
            ElementType::Tri6 => 6,
            ElementType::Qua10 => 10,
            ElementType::Tet10 => 10,
            ElementType::Hex27 => 27,
        }
    }
}

impl From<i32> for ElementType {
    fn from(value: i32) -> Self {
        match value {
            1 => Self::Lin2,
            2 => Self::Tri3,
            3 => Self::Qua4,
            4 => Self::Tet4,
            5 => Self::Hex8,
            _ => panic!("not implemented or doesn't exist'"),
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct ElementBlock {
    entity_dim: i32,
    entity_tag: i32,
    element_type: ElementType,
    num_elements_in_block: usize,
    element_tags: Vec<usize>,
    elements: Vec<usize>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Elements {
    num_entity_blocks: usize,
    num_elements: usize,
    min_element_tag: usize,
    max_element_tag: usize,
    sparse_tags: bool,
    element_blocks: Vec<ElementBlock>,
}

#[derive(Debug, PartialEq)]
pub struct Nodes {
    num_entity_blocks: usize,
    num_nodes: usize,
    min_node_tag: usize,
    max_node_tag: usize,
    sparse_tags: bool,
    node_blocks: Vec<NodeBlock>,
}

#[derive(Debug, PartialEq)]
pub struct PhysicalName {
    dimension: i32,
    physical_tag: i32,
    name: Vec<u8>,
}

#[derive(Debug, PartialEq)]
pub struct PhysicalNames {
    num_physical_names: usize,
    physical_names: Vec<PhysicalName>,
}

#[derive(Debug, PartialEq)]
pub struct PointEntity {
    tag: i32,
    point: Node,
    num_physical_tags: usize,
    physical_tags: Vec<i32>,
}

#[derive(Debug, PartialEq)]
pub struct CurveEntity {
    tag: i32,
    point_min: Node,
    point_max: Node,
    num_physical_tags: usize,
    physical_tags: Vec<i32>,
    num_bounding_points: usize,
    bounding_points: Vec<i32>, // sign encodes orientation
}

#[derive(Debug, PartialEq)]
pub struct SurfaceEntity {
    tag: i32,
    point_min: Node,
    point_max: Node,
    num_physical_tags: usize,
    physical_tags: Vec<i32>,
    num_bounding_curves: usize,
    bounding_curves: Vec<i32>, // sign encodes orientation: - => invert
}

#[derive(Debug, PartialEq)]
pub struct VolumeEntity {
    tag: i32,
    point_min: Node,
    point_max: Node,
    num_physical_tags: usize,
    physical_tags: Vec<i32>,
    num_bounding_surfaces: usize,
    bounding_surfaces: Vec<i32>, // sign encodes orientation: - => invert
}

#[derive(Debug, PartialEq)]
pub struct Entities {
    num_points: usize,
    num_curves: usize,
    num_surfaces: usize,
    num_volumes: usize,
    point_entities: Vec<PointEntity>,
    curve_entities: Vec<CurveEntity>,
    surface_entities: Vec<SurfaceEntity>,
    volume_entities: Vec<VolumeEntity>,
}

// The first is interpreted as a time step index (starting at 0), the second as the number of field components of the data in the view (1, 3 or 9), the third as the number of entities (nodes or elements) in the view, and the fourth as the partition index for the view data (0 for no partition).

#[derive(Debug, PartialEq)]
pub struct NodeData {
    string_tags: Vec<Vec<u8>>,
    real_tags: Vec<f64>,
    time_step: i32,
    num_components: usize,
    num_entities: usize,
    partition_index: Option<i32>,
    node_tags: Vec<i32>,
    node_data: Vec<f64>,
}

// $ElementData
//   numStringTags(ASCII int)
//   stringTag(string) ...
//   numRealTags(ASCII int)
//   realTag(ASCII double) ...
//   numIntegerTags(ASCII int)
//   integerTag(ASCII int) ...
//   elementTag(int) value(double) ...
//   ...
// $EndElementData
#[derive(Debug, PartialEq)]
pub struct ElementData {
    string_tags: Vec<Vec<u8>>,
    real_tags: Vec<i32>,
    element_tags: Vec<i32>,
    element_data: Vec<f64>,
}

// $ElementNodeData
//   numStringTags(ASCII int)
//   stringTag(string) ...
//   numRealTags(ASCII int)
//   realTag(ASCII double) ...
//   numIntegerTags(ASCII int)
//   integerTag(ASCII int) ...
//   elementTag(int) numNodesPerElement(int) value(double) ...
//   ...
// $EndElementNodeData
#[derive(Debug, PartialEq)]
pub struct ElementNodeData {
    string_tags: Vec<Vec<u8>>,
    real_tags: Vec<i32>,
    element_tags: Vec<i32>,
    element_data: Vec<f64>,
}
