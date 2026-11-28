//! The contract hash: SHA-256 over the RFC 8785 (JCS) canonical JSON of the semantic parts.
//!
//! Prose, tier, format version, line numbers and the file path are excluded.

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::model::Obligation;

/// The exact object that is canonicalized and hashed.
pub fn contract_projection(o: &Obligation) -> Value {
    let generators: Map<String, Value> = o
        .generators
        .0
        .iter()
        .map(|(param, g)| (param.clone(), Value::String(g.strategy.clone())))
        .collect();
    json!({
        "id": o.id,
        "target": o.target.to_string(),
        "witness": o.witness.as_ref().map(ToString::to_string),
        "signature": {
            "name": o.signature.name,
            "params": o.signature.params.iter()
                .map(|p| json!({ "name": p.name, "type": p.ty }))
                .collect::<Vec<_>>(),
            "returns": o.signature.returns,
        },
        "requires": o.requires.iter().map(|c| c.expr.as_str()).collect::<Vec<_>>(),
        "ensures": o.ensures.iter()
            .map(|c| json!({ "name": c.name, "expr": c.expr }))
            .collect::<Vec<_>>(),
        "raises": o.raises.iter()
            .map(|c| json!({ "exception": c.exception, "name": c.name, "expr": c.expr }))
            .collect::<Vec<_>>(),
        "modifies": o.modifies.params,
        "generators": generators,
        "helpers": o.helpers.iter().map(|h| h.code.as_str()).collect::<Vec<_>>(),
    })
}

/// The canonical JSON bytes of [`contract_projection`].
pub fn canonical_contract(o: &Obligation) -> Vec<u8> {
    // The projection holds only strings, arrays, objects and null; canonicalizing such a
    // value cannot fail.
    serde_json_canonicalizer::to_vec(&contract_projection(o))
        .expect("a JSON value without floats always canonicalizes")
}

/// Lowercase hex SHA-256 of [`canonical_contract`].
pub fn contract_hash(o: &Obligation) -> String {
    hex::encode(Sha256::digest(canonical_contract(o)))
}
