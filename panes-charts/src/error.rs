use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum ChartError {
    #[error("domain must have a finite, positive span: {0}..{1}")]
    Domain(f64, f64),
    #[error("invalid panel, text measurement or projected coordinate")]
    Geometry,
    #[error("duplicate series, node or event key {0}")]
    Duplicate(u64),
    #[error("category index {0} is outside the supplied labels")]
    Category(f64),
    #[error("link references an unknown node {0}")]
    UnknownNode(u64),
    #[error("negative donut weight {0}")]
    NegativeWeight(f64),
    #[error("range is outside retained history")]
    Outside,
    #[error("history requires a positive, representable capacity")]
    Capacity,
    #[error("sample or annotation coordinate is not finite")]
    Coordinate,
}
