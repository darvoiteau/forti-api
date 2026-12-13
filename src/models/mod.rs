use serde_json::{Value, Error};

pub mod address;
pub mod services;
pub mod policy;

pub type JsonObject = Vec<(String, serde_json::Value)>;
pub type JsonObjects = Vec<JsonObject>;


pub trait ModelObj{

    fn get_deserialzed_obj(&self) -> &JsonObjects;
    fn set_desezialzed_obj(&mut self) -> &mut JsonObjects;
    fn set_model_attribute(&mut self);
    fn deserialize(&mut self, json: &str) -> Result<(), serde_json::Error> {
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
        println!("Nombre d'objets reçus : {}", objects.len());
        *self.set_desezialzed_obj() = objects
            .into_iter()
            .filter_map(|object| {
                object.as_object().map(|map| {
                    map.iter()
                        .map(|(key, value)| (key.clone(), value.clone()))
                        .collect()
                })
            })
            .collect();

            println!("Nombre d'objets désérialisés : {}", self.set_desezialzed_obj().len());
        //Call this method to fill attribute depending of the model (addr, service, policy, ...) after the deserialization
        self.set_model_attribute();

        Ok(())
    }

    fn serialize(&self, field_names: &[&str], field_values: &[&Vec<String>]) -> String {
        let mut objects = Vec::new();
        let object_count = field_values.first().map_or(0, |values| values.len());

        for i in 0..object_count {
            let mut object = serde_json::Map::new();

            for (field, values) in field_names.iter().zip(field_values.iter()) {
                if let Some(value) = values.get(i) {
                    object.insert(field.to_string(), serde_json::json!(value));
                }
            }

            objects.push(serde_json::Value::Object(object));
        }

        serde_json::to_string(&serde_json::Value::Array(objects)).unwrap_or_default()
    }

    //A modifier par les champs définis de chaque objet en guise d'attribut, plus besoin de l'objet type JSON
    //Utiliser les vecteurs d'attribut "name" de chaque objet au lieu de l'objet JsonObjects
    fn read_obj(&self, obj_name: Vec<String>, objects: &JsonObjects){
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
    fn obj_exist(&self, obj_name: Vec<String>, objects: &JsonObjects) -> bool{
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

    fn read_fields(&self, field_names: &[&str], objects: &JsonObjects) -> Vec<Vec<serde_json::Value>> {
        objects
            .iter()
            .map(|object| {
                field_names
                    .iter()
                    .map(|field| {
                        object
                            .iter()
                            .find(|(key, _)| key == field)
                            .map(|(_, value)| value.clone())
                            .unwrap_or(serde_json::Value::Null)
                    })
                    .collect()
            })
            .collect()
    }


}
