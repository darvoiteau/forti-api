use crate::models::ModelObj;

pub type JsonObject = Vec<(String, serde_json::Value)>;
pub type JsonObjects = Vec<JsonObject>;

#[derive(Clone)]
pub struct ModelAddr{
    deserialzed_obj: JsonObjects,
    name: Vec<String>,
    uuid: Vec<String>,
    kind: Vec<String>,
    subnet: Vec<String>,
    geography: Vec<String>,
    dynamic: Vec<String>,
    fqdn: Vec<String>,
    mac: Vec<String>,
}

impl ModelObj for ModelAddr{
    fn get_deserialzed_obj(&self) -> &JsonObjects {
        &self.deserialzed_obj
    }

    fn set_desezialzed_obj(&mut self) -> &mut JsonObjects {
        &mut self.deserialzed_obj
    }

    fn set_model_attribute(&mut self) {
        let fields = &self.read_fields(&["name", "uuid", "type", "subnet", "geography", "dynamic", "fqdn", "mac"],&self.deserialzed_obj,);

                for elem in fields {
                    self.name.push(
                        elem[0].as_str().unwrap_or("").to_string()
                    );

                    self.uuid.push(
                        elem[1].as_str().unwrap_or("").to_string()
                    );

                    self.kind.push(
                        elem[2].as_str().unwrap_or("").to_string()
                    );

                    if elem[2] == "ipmask"{
                        self.subnet.push(elem[3].as_str().unwrap_or("").to_string());
                    }
                    else if elem[2] == "geography"{
                        self.geography.push(elem[4].as_str().unwrap_or("").to_string());
                    }
                    else if elem[2] == "dynamic"{
                        self.dynamic.push(elem[5].as_str().unwrap_or("").to_string());
                    }
                    else if elem[2] == "fqdn"{
                        self.fqdn.push(elem[6].as_str().unwrap_or("").to_string());
                    }
                    else if elem[2] == "mac"{
                        self.mac.push(elem[7].as_str().unwrap_or("").to_string());
                    }


                }

    }
}

impl ModelAddr{

    pub fn get_name(&self) -> &Vec<String>{
        &self.name
    }

    pub fn get_uuid(&self) -> &Vec<String>{
        &self.uuid
    }

    pub fn get_kind(&self) -> &Vec<String>{
        &self.kind
    }
    //A compléter manque les autres types que fqdn
    pub fn get_fqdn(&self) -> &Vec<String>{
        &self.fqdn
    }

    pub fn set_name(&mut self, name: Vec<String>){
        self.name = name;
    }

    pub fn set_uuid(&mut self, uuid: Vec<String>){
        self.uuid = uuid;
    }

    pub fn set_kind(&mut self, kind: Vec<String>){
        self.kind = kind;
    }



    pub fn new() -> Self{
     Self {
         deserialzed_obj: JsonObjects::new(),
         name : Vec::new(),
         uuid: Vec::new(),
         kind: Vec::new(),
         subnet: Vec::new(),
         geography: Vec::new(),
         dynamic: Vec::new(),
         fqdn: Vec::new(),
         mac: Vec::new(),
     }
    }
}

#[derive(Clone)]
pub struct ModelAddrGrp{
    deserialzed_obj: JsonObjects,
    name: Vec<String>,
    uuid: Vec<String>,
    member: Vec<String>,



}

impl ModelObj for ModelAddrGrp{
    fn get_deserialzed_obj(&self) -> &JsonObjects {
        &self.deserialzed_obj
    }

    fn set_desezialzed_obj(&mut self) -> &mut JsonObjects {
        &mut self.deserialzed_obj
    }

    fn set_model_attribute(&mut self) {
        let fields = &self.read_fields(&["name", "uuid", "member"],&self.deserialzed_obj,);

                for elem in fields {
                    self.name.push(
                        elem[0].as_str().unwrap_or("").to_string()
                    );

                    self.uuid.push(
                        elem[1].as_str().unwrap_or("").to_string()
                    );

                    self.member.push(
                        elem[2].as_str().unwrap_or("").to_string()
                    );
                }

    }

}

impl ModelAddrGrp{

    pub fn get_name(&self) -> &Vec<String>{
        &self.name
    }

    pub fn get_uuid(&self) -> &Vec<String>{
        &self.uuid
    }

    pub fn get_member(&self) -> &Vec<String>{
        &self.member
    }

    pub fn set_name(&mut self, name: Vec<String>){
        self.name = name;
    }

    pub fn set_uuid(&mut self, uuid: Vec<String>){
        self.uuid = uuid;
    }

    pub fn set_member(&mut self, member: Vec<String>){
        self.member = member;
    }

    pub fn new() -> Self{
     Self {
         deserialzed_obj: JsonObjects::new(),
         name: Vec::new(),
         uuid: Vec::new(),
         member: Vec::new(),
     }
    }
}
