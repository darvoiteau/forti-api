use crate::models::ModelObj;

pub type JsonObject = Vec<(String, serde_json::Value)>;
pub type JsonObjects = Vec<JsonObject>;

pub struct ModelAddr{
    deserialzed_obj: JsonObjects,
    addr_name: Vec<String>,
    uuid: Vec<String>,
    addr_type: Vec<String>,
}

impl ModelObj for ModelAddr{

}

impl ModelAddr{

    pub fn get_addr_name(&self) -> &Vec<String>{
        &self.addr_name
    }

    pub fn get_uuid(&self) -> &Vec<String>{
        &self.uuid
    }

    pub fn get_addr_type(&self) -> &Vec<String>{
        &self.addr_type
    }

    pub fn set_addr_name(&mut self) -> &mut Vec<String>{
        &mut self.addr_name
    }

    pub fn set_uuid(&mut self) -> &mut Vec<String>{
        &mut self.uuid
    }

    pub fn set_addr_type(&mut self) -> &mut Vec<String>{
        &mut self.addr_type
    }



    pub fn new(obj: JsonObjects) -> Self{
     Self {
         deserialzed_obj: obj,
         addr_name : Vec::new(),
         uuid: Vec::new(),
         addr_type: Vec::new(),
     }
    }
}


pub struct ModelAddrGrp{
    deserialzed_obj: JsonObjects,
    addrgrp_name: Vec<String>,
    uuid: Vec<String>,
    member: Vec<String>,



}

impl ModelObj for ModelAddrGrp{

}

impl ModelAddrGrp{

    pub fn get_addrgrp_name(&self) -> &Vec<String>{
        &self.addrgrp_name
    }

    pub fn get_uuid(&self) -> &Vec<String>{
        &self.uuid
    }

    pub fn get_member(&self) -> &Vec<String>{
        &self.member
    }

    pub fn set_addrgrp_name(&mut self) -> &mut Vec<String>{
        &mut self.addrgrp_name
    }

    pub fn set_uuid(&mut self) -> &mut Vec<String>{
        &mut self.uuid
    }

    pub fn set_member(&mut self) -> &mut Vec<String>{
        &mut self.member
    }

    pub fn new(obj: JsonObjects) -> Self{
     Self {
         deserialzed_obj: obj,
         addrgrp_name: Vec::new(),
         uuid: Vec::new(),
         member: Vec::new(),
     }
    }
}
