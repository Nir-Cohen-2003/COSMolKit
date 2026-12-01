//! Task-specific DSSTox comparison, using the public indexed MSReady batch.
use crate::{Result, tasks, value::Value};
use cosmolkit::{
    MsReadyBatchInputParams, MsReadyBatchParams, MsReadyParams, MsReadyStatus,
    msready_from_smiles_list,
};
use serde::Deserialize;
use serde_json::{Value as Json, json};

pub const TASKS: &[(&str, &str)] = &[("dsstox_msready", "dsstox_msready")];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    id: String,
    smiles: String,
    target: String,
    component_keys: Vec<String>,
    whole_key: Option<String>,
    canonical_fragments: Vec<String>,
}

pub fn profiles() -> Vec<Json> {
    vec![
        json!({"projection":"full_key_set","reference":"rdkit-2026.09.2"}),
        json!({"projection":"literal_smiles","reference":"rdkit-2026.09.2"}),
    ]
}
pub fn normalize(profile: Json) -> Result<Json> {
    if profiles().contains(&profile) {
        Ok(profile)
    } else {
        Err("invalid DSSTox profile".into())
    }
}
fn text_list(values: impl IntoIterator<Item = String>) -> Value {
    Value::List(values.into_iter().map(Value::Text).collect())
}
/// Output includes the primary projection and product identities for reporting.
pub fn evaluate(profiles: &[Json], rows: &[String], threads: usize) -> Result<Vec<Vec<Vec<u8>>>> {
    let inputs = rows
        .iter()
        .map(|r| serde_json::from_str::<Input>(r))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    if inputs.iter().any(|i| {
        i.id.is_empty()
            || i.whole_key.as_ref().is_some_and(|key| key.len() != 27)
            || i.canonical_fragments.len() != i.component_keys.len()
    }) {
        return Err("invalid DSSTox input identity/reference".into());
    }
    let smiles = inputs.iter().map(|i| i.smiles.clone()).collect::<Vec<_>>();
    let batch = msready_from_smiles_list(
        &smiles,
        &MsReadyBatchInputParams::Shared(MsReadyParams::default()),
        &MsReadyBatchParams {
            n_jobs: Some(threads),
            progress_bar: false,
        },
    )?;
    batch
        .records
        .into_iter()
        .map(|record| match (record.result, record.error) {
            (Some(result), None) => {
                let products = match result.status {
                    MsReadyStatus::Products(p) => p,
                    MsReadyStatus::NoEligibleComponent => Vec::new(),
                };
                let mut keys = products
                    .iter()
                    .map(|p| p.inchi_key.clone())
                    .collect::<Vec<_>>();
                keys.sort();
                keys.dedup();
                let literal = products
                    .iter()
                    .map(|p| p.canonical_smiles.as_str())
                    .collect::<Vec<_>>()
                    .join(".");
                let details = Value::List(
                    products
                        .iter()
                        .map(|p| {
                            Value::List(vec![
                                Value::Text(p.inchi_key.clone()),
                                Value::Text(p.canonical_smiles.clone()),
                                Value::UInt(p.multiplicity as u64),
                            ])
                        })
                        .collect(),
                );
                Ok(profiles
                    .iter()
                    .map(|p| {
                        let primary = if p["projection"] == "full_key_set" {
                            text_list(keys.clone())
                        } else {
                            Value::Text(literal.clone())
                        };
                        tasks::success(Value::List(vec![primary, details.clone()]))
                    })
                    .collect())
            }
            (None, Some(error)) => Ok(profiles
                .iter()
                .map(|_| tasks::failed_error(&error))
                .collect()),
            _ => Err("invalid indexed MSReady batch record".into()),
        })
        .collect()
}

pub fn primary_equal(expected: &[u8], actual: &[u8]) -> Result<bool> {
    if expected.first() != Some(&0) || actual.first() != Some(&0) {
        return Ok(false);
    }
    let (Value::List(e), Value::List(a)) = (
        crate::value::decode(&expected[1..])?,
        crate::value::decode(&actual[1..])?,
    ) else {
        return Err("invalid DSSTox projection".into());
    };
    Ok(e.first()
        .zip(a.first())
        .is_some_and(|(e, a)| e.equivalent(a)))
}

/// Lossless JSON representation for task-specific full-row diagnostics.
pub fn diagnostic(bytes: &[u8]) -> Result<Json> {
    fn convert(v: Value) -> Json {
        match v {
            Value::Null => Json::Null,
            Value::Bool(v) => json!(v),
            Value::Int(v) => json!(v),
            Value::UInt(v) => json!(v),
            Value::Float(v) => json!(f64::from_bits(v)),
            Value::Text(v) => json!(v),
            Value::Bytes(v) => json!(v),
            Value::List(v) => Json::Array(v.into_iter().map(convert).collect()),
        }
    }
    Ok(convert(crate::value::decode(&bytes[1..])?))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dsstox_msready_keeps_all_products_and_compares_full_key() {
        let rows = vec![
            include_str!("../testdata/corpora/dsstox_msready.jsonl")
                .lines()
                .next()
                .unwrap()
                .to_owned(),
        ];
        let result = evaluate(&profiles(), &rows, 1).unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].len(), 2);
        let expected = tasks::success(Value::List(vec![
            text_list(vec!["LFQSCWFLJHTTHZ-UHFFFAOYSA-N".into()]),
            Value::List(vec![]),
        ]));
        assert!(primary_equal(&expected, &result[0][0]).unwrap());
        let wrong_layer = tasks::success(Value::List(vec![
            text_list(vec!["LFQSCWFLJHTTHZ-UHFFFAOYSA-M".into()]),
            Value::List(vec![]),
        ]));
        assert!(!primary_equal(&wrong_layer, &result[0][0]).unwrap());
        let subset = tasks::success(Value::List(vec![text_list(vec![]), Value::List(vec![])]));
        assert!(!primary_equal(&subset, &result[0][0]).unwrap());
        let mixture = serde_json::json!({"id":"mixture", "smiles":"CCO.CC(=O)O",
            "target":"CCO", "component_keys":["LFQSCWFLJHTTHZ-UHFFFAOYSA-N"],
            "whole_key":"LFQSCWFLJHTTHZ-UHFFFAOYSA-N", "canonical_fragments":["CCO"]})
        .to_string();
        let mixture_result = evaluate(&profiles(), &[mixture], 1).unwrap();
        let Value::List(values) = crate::value::decode(&mixture_result[0][0][1..]).unwrap() else {
            panic!("invalid output")
        };
        let Value::List(products) = &values[1] else {
            panic!("invalid products")
        };
        assert_eq!(products.len(), 2);
        assert!(!primary_equal(&expected, &mixture_result[0][0]).unwrap());
    }
}
