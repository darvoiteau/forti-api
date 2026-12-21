/* Mod.rs is a main file of the models folder. It contain the main trait that model objects derive
 * ModelObj is the name of this main Trait. Objects that derives of this Trait are in this folder (models)
 * Objects of ModelObj are objects directly used to modelize fortigate firewall objects
 * It permit to manipulate firewall objects easily for the user without JSON.
 * The user can manipulate firewall objects directly by the modification of values of pre-defined fields (name, id, type, ...)
 * and the lib do the rest for the user (data consistance verification, serialize to json before api call, ...)
 */



//Import module/crate of the lib itself
pub mod address;
pub mod services;
pub mod policy;

//Specific data structure type to make more easier the json data manipulation
pub type JsonObject = Vec<(String, serde_json::Value)>;
pub type JsonObjects = Vec<JsonObject>;


/*
 * Represents the different data structures supported when serializing FortiGate objects.
 *
 * This enum allows the serialization function to handle multiple attribute formats
 * without requiring a separate serialization method for each model field.
 *
 * Each variant represents a different JSON structure:
 *
 * - Simple: A Vec<String> containing one simple value per object.
 *   Example: ["forti_api", "forti_api2"].
 *
 * - Nested: A Vec<Vec<String>> containing a list of simple values per object.
 *   Example: [["port1", "port2"], ["port3"]].
 *
 * - Object: A Vec<String> where each value is wrapped inside a JSON object
 *   using the provided field name.
 *   Example: ["08:00:27:08:33:69"] with key "macaddr".
 *
 * - ObjectNested: A Vec<Vec<String>> where each value is wrapped inside a JSON
 *   object using the provided field name.
 *   Example: [["forti_api", "forti_api2"]] with key "name".
 *
 * The enum is used when calling the model's serialize() method.
 * The field names and their corresponding FieldValue variants must be provided
 * in the same order.
 */

pub enum FieldValue<'a> {
    Simple(&'a Vec<String>),
    Nested(&'a Vec<Vec<String>>),
    Object(&'a Vec<String>, &'a str),
    ObjectNested(&'a Vec<Vec<String>>, &'a str),
}

//The main trait
pub trait ModelObj{

    fn get_deserialzed_obj(&self) -> &JsonObjects; //Get the deserialized obj => a Vec that contain one JSON object by index
    fn set_desezialzed_obj(&mut self) -> &mut JsonObjects; //Modify the deserialized object contained in a attribute
    fn set_model_attribute(&mut self); //Create the model depending of the firewall object type with the Vec that contain one JSON object by index

    /*Deserialize the received objects from the Fortigate API.
     * It convert the raw JSON to a Vec that contain one JSON object by index
     * The type of this Vec is JsonObjects and it will be the deserialzed_obj attribute
     */
    fn deserialize(&mut self, json: &str) -> Result<(), serde_json::Error> {
        let value: serde_json::Value = serde_json::from_str(json)?;

        let objects = match value {
            serde_json::Value::Array(items) => items,

            serde_json::Value::Object(mut map) => {
                // Fortigate response that contain a list in "results"
                if let Some(results) = map.remove("results") {
                    match results {
                        serde_json::Value::Array(items) => items,
                        serde_json::Value::Object(_) => vec![results],
                        _ => vec![],
                    }
                } else {
                    // Response that contain only one object
                    vec![serde_json::Value::Object(map)]
                }
            }

            _ => vec![],
        };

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


        //Call this method to fill attribute depending of the model (addr, service, policy, ...) after the deserialization
        self.set_model_attribute();

        Ok(())
    }



    /*Serialize the received fields name and related values modified by the user to a Raw JSON
     * This Raw JSON will be ready to be send to the Fortigate API as the body of a POST request
     */
    fn serialize(&self, field_names: &[&str], field_values: &[FieldValue]) -> String {
        let mut objects = Vec::new();
        let object_count = field_values.first().map_or(0, |value| match value {
            FieldValue::Simple(v) => v.len(),
            FieldValue::Nested(v) => v.len(),
            FieldValue::Object(v, _) => v.len(),
            FieldValue::ObjectNested(v, _) => v.len(),
        });

        for i in 0..object_count {
            let mut object = serde_json::Map::new();

            for (field, values) in field_names.iter().zip(field_values.iter()) {
                let value = match values {
                    FieldValue::Simple(v) => v.get(i).map(|v| serde_json::json!(v)),
                    FieldValue::Nested(v) => v.get(i).map(|v| serde_json::json!(v)),
                    FieldValue::Object(v, key) => v.get(i).map(|item| serde_json::json!([{(*key): item}])),
                    FieldValue::ObjectNested(v, key) => v.get(i).map(|items| serde_json::json!(items.iter().map(|item| serde_json::json!({(*key): item})).collect::<Vec<_>>())),
                };

                if let Some(value) = value {
                    object.insert(field.to_string(), value);
                }
            }

            objects.push(serde_json::Value::Object(object));
        }

        serde_json::to_string(&serde_json::Value::Array(objects)).unwrap_or_default()
    }

    /* A fonction to display a specific given object in fortigate API response
     * It search the object by the given name from the user in the Vec that contain one JSON object by index
     */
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

    /* A fonction that return a bool (true or false) if the object returned by the forti api exist or not
     * It search the object by the given name from the user in the Vec that contain one JSON object by index
     */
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

    /*A Method used in the modelization object process. The method set_model_attribute use this method.
     * set_model_attribute method give to read_fields a list of wanted fields depending of the firewall object type.
     * The read_fields take these fields, extract the values of these fields in the JSON and return
     * values in a Vec of Vec of type "Value"
     */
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
