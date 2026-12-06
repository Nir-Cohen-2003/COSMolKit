//! Ordered DSSTox projections through the scalar Native MSReady facade.
use crate::{Result, tasks, value::Value};
use cosmolkit::{MsReadyParams, MsReadyStatus, msready_from_smiles};
use rayon::prelude::*;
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
        json!({"projection":"full_key_set","reference":format!("rdkit-{}", tasks::RDKIT)}),
        json!({"projection":"literal_smiles","reference":format!("rdkit-{}", tasks::RDKIT)}),
    ]
}
pub fn normalize(profile: Json) -> Result<Json> {
    if profiles().contains(&profile) {
        Ok(profile)
    } else {
        Err("invalid DSSTox profile".into())
    }
}

pub fn evaluate(
    profiles: &[Json],
    rows: &[String],
    pool: &rayon::ThreadPool,
) -> Result<Vec<Vec<Vec<u8>>>> {
    pool.install(|| {
        rows.par_iter()
            .map(|row| -> Result<Vec<Vec<u8>>> {
                let input: Input = serde_json::from_str(row)?;
                if input.id.is_empty()
                    || input.whole_key.as_ref().is_some_and(|key| key.len() != 27)
                    || input.canonical_fragments.len() != input.component_keys.len()
                {
                    return Err("invalid DSSTox input identity/reference".into());
                }
                // These fields are frozen references, not inputs to the native transform.
                let _ = input.target;
                let result = msready_from_smiles(&input.smiles, &MsReadyParams::default());
                Ok(profiles
                    .iter()
                    .map(|profile| match &result {
                        Err(error) => tasks::failed_error(error),
                        Ok(result) => {
                            let products = match &result.status {
                                MsReadyStatus::Products(products) => products.as_slice(),
                                MsReadyStatus::NoEligibleComponent => &[],
                            };
                            let value = if profile["projection"] == "full_key_set" {
                                let mut keys: Vec<_> =
                                    products.iter().map(|p| p.inchi_key.clone()).collect();
                                keys.sort();
                                keys.dedup();
                                Value::List(keys.into_iter().map(Value::Text).collect())
                            } else {
                                Value::Text(
                                    products
                                        .iter()
                                        .map(|p| p.canonical_smiles.as_str())
                                        .collect::<Vec<_>>()
                                        .join("."),
                                )
                            };
                            tasks::success(value)
                        }
                    })
                    .collect())
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dsstox_msready_projection_preserves_full_keys_products_and_literal() {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(2)
            .build()
            .unwrap();
        let rows = include_str!("../testdata/corpora/dsstox_msready.jsonl")
            .lines()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let output = evaluate(&profiles(), &rows, &pool).unwrap();
        let expected = tasks::success(Value::List(vec![Value::Text(
            "LFQSCWFLJHTTHZ-UHFFFAOYSA-N".into(),
        )]));
        assert_eq!(output[0][0], expected);
        assert_ne!(
            output[0][0],
            tasks::success(Value::List(vec![Value::Text(
                "LFQSCWFLJHTTHZ-UHFFFAOYSA-M".into()
            )]))
        );
        assert_eq!(output[0][1], tasks::success(Value::Text("CCO".into())));
        assert_ne!(output[0][1], tasks::success(Value::Text("OCC".into())));
        let mixture = json!({"id":"mixture", "smiles":"CCO.CC(=O)O", "target":"CCO", "component_keys":["LFQSCWFLJHTTHZ-UHFFFAOYSA-N"], "whole_key":"LFQSCWFLJHTTHZ-UHFFFAOYSA-N", "canonical_fragments":["CCO"]}).to_string();
        let mixture_keys = tasks::success(Value::List(vec![
            Value::Text("LFQSCWFLJHTTHZ-UHFFFAOYSA-N".into()),
            Value::Text("QTBSBXVTEAMEQO-UHFFFAOYSA-N".into()),
        ]));
        assert_eq!(
            evaluate(&profiles(), &[mixture], &pool).unwrap()[0][0],
            mixture_keys
        );
        assert_ne!(mixture_keys, expected);
    }
}
