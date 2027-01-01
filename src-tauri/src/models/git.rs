use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct GitAvailability {
    pub installed: bool,
    pub version: Option<String>,
}
