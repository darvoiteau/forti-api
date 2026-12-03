use serde_json::{Value, Error};

pub mod address;

pub type JsonObject = Vec<(String, serde_json::Value)>;
pub type JsonObjects = Vec<JsonObject>;


pub trait ModelObj{
    fn deserialize(json: &str) -> Result<JsonObjects, serde_json::Error> {
            let value: serde_json::Value = serde_json::from_str(json)?;

            let objects = match value {
                serde_json::Value::Array(items) => items,

                serde_json::Value::Object(mut map) => {
                    // Réponse FortiGate contenant une liste dans "results"
                    if let Some(results) = map.remove("results") {
                        match results {
                            serde_json::Value::Array(items) => items,
                            serde_json::Value::Object(_) => vec![results],
                            _ => vec![],
                        }
                    } else {
                        // Réponse contenant un seul objet
                        vec![serde_json::Value::Object(map)]
                    }
                }

                _ => vec![],
            };

            Ok(objects
                .into_iter()
                .filter_map(|object| {
                    object.as_object().map(|map| {
                        map.iter()
                            .map(|(key, value)| (key.clone(), value.clone()))
                            .collect()
                    })
                })
                .collect())

            /*usage
             * let data = ModelObj::deserialize(json)?;

             let name = &data["name"];

             println!("Nom : {}", name);

             let json = ModelObj::serialize(&data)?;
             */
        }
    fn serialize() -> Vec<String>;
    fn read_obj() -> Vec<String>;
}
