//! The one definition of each record of a delivery, as JSON Schema: the
//! shape that each store's copy of the record is held to
//! (each-stores-copy-of-a-weir-record-shape-is-held-to-weirs-one-definition,
//! weir-delivery-alone-spells-a-deliverys-records).

/// weir's one definition of each record of a delivery, the text of a closed
/// JSON Schema of draft 2020-12 with no reference: a delivery's, a
/// handover's, a confirmation's and a known name's. Each names its format in
/// `properties.format.const`, and no permission, which each store names for
/// itself
/// (each-stores-copy-of-a-weir-record-shape-is-held-to-weirs-one-definition,
/// weir-delivery-alone-spells-a-deliverys-records).
pub const DEFINITIONS: [&str; 4] = [
    include_str!("../definitions/Delivery.schema.json"),
    include_str!("../definitions/Handover.schema.json"),
    include_str!("../definitions/Confirmation.schema.json"),
    include_str!("../definitions/Known.schema.json"),
];
