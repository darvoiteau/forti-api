use serde_json::{Value, Error};

pub mod address;
pub mod services;
pub mod policy;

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

    fn serialize(objects: &JsonObjects) -> String {
        let array: Vec<serde_json::Value> = objects
            .iter()
            .map(|pairs| {
                let map: serde_json::Map<String, serde_json::Value> = pairs
                    .iter()
                    .cloned()
                    .collect();
                serde_json::Value::Object(map)
            })
            .collect();

        serde_json::to_string(&serde_json::Value::Array(array)).unwrap_or_default()
    }

    //A modifier par les champs définis de chaque objet en guise d'attribut, plus besoin de l'objet type JSON
    //Utiliser les vecteurs d'attribut "name" de chaque objet au lieu de l'objet JsonObjects
    fn read_obj(obj_name: Vec<String>, objects: &JsonObjects){
        for elem in objects{
            let has_all_keys = obj_name
                        .iter()
                        .all(|target_key| elem.iter().any(|(k, _)| k == target_key));

                    if has_all_keys {
                        println!("{:?}", elem);
                    }
                    else{
                        println!("The object does not found in the API response");
                    }
        }
    }

    //A modifier par les champs définis de chaque objet en guise d'attribut, plus besoin de l'objet type JSON
    //Utiliser les vecteurs d'attribut "name" de chaque objet au lieu de l'objet JsonObjects
    fn obj_exist(obj_name: Vec<String>, objects: &JsonObjects) -> bool{
        let mut is_exist: bool = false;
        for elem in objects{
            let has_all_keys = obj_name
                        .iter()
                        .all(|target_key| elem.iter().any(|(k, _)| k == target_key));

                    if has_all_keys {
                        is_exist = true;
                    }
                    else{
                        is_exist = false;
                    }
        }
        is_exist
    }

}
