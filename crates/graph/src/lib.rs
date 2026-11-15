//! The pipeline document and the rules that edit it.
//!
//! This crate does not draw. The window and the worker both call it, so a
//! wire that the canvas accepts is the wire the worker will run.

mod connect;
mod editor;
mod feature;
mod file;
mod flow;
mod geom;
mod model;
mod protocol;
mod sniff;
mod state;
mod template;
mod types;
mod vars;

pub use connect::{
    LinkEnd, Reject, SnapCandidate, edge_problem, output_types, pick_snap, produced_type,
    reject_message, try_connect, type_pair_label, would_cycle,
};
pub use editor::Document;
pub use feature::{CATALOG, FeatureDef, ParamDef, ParamKind, feature, features_in, groups};
pub use file::{
    FileError, is_variable_name, load_path, load_str, recovery_path, save_atomic, to_json,
};
pub use flow::validate_condition;
pub use geom::{
    Camera, GRID_PX, Point, Rect, SNAP_RADIUS_PX, fit_camera, point_in_rect, snap_grid, zoom_toward,
};
pub use model::{
    Anchor, DockSizes, Edge, Frame, Graph, HEADER_PAIRS, LEGEND_PRESETS, Mark, MarkKind, Node,
    Placed, PortRecord, Presentation, VarKind, Variable, ancestors, bounds_of, dependency_key,
    descendants, duplicate_headers, empty_mapping, frame_members, header_pairs, legend_preset,
    legend_preset_name, python_arg_names, python_signature, run_fingerprint, sinks,
};
pub use protocol::{
    CHART_POINT_CAP, CellText, ColumnStats, Job, JobOp, PREVIEW_ROW_CAP, Reply, RunMode,
    TABLE_WINDOW, WorkerError, cell_text, decode_frame, encode_frame, read_frame, status_line,
    write_frame,
};
pub use sniff::{csv_headers, csv_headers_after, sniff_separator};
pub use state::{ExecState, NodeState};
pub use template::{
    NodeTemplate, TEMPLATE_FORMAT, TEMPLATE_VERSION, TemplateParam, TemplatePort, load_template,
};
pub use types::TypeName;
pub use vars::{
    TextPiece, apply_overrides, bound_names, parse_value, referenced_vars, split_references,
    substitute, value_text_of,
};

pub const FORMAT: &str = "ohmypipeline";
pub const VERSION: u32 = 2;
/// Oldest file version `load_str` accepts.
pub const MIN_VERSION: u32 = 1;
pub const CARD_WIDTH: f32 = 220.0;

/// Output nodes are wider so a table or a plot can sit on the card.
pub fn card_width(feature: &str) -> f32 {
    match feature {
        "chart" => 360.0,
        "preview_table" => 300.0,
        _ => CARD_WIDTH,
    }
}
