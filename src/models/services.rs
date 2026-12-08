use crate::models::ModelObj;

pub type JsonObject = Vec<(String, serde_json::Value)>;
pub type JsonObjects = Vec<JsonObject>;

pub struct ModelSvc{
    deserialzed_obj: JsonObjects,
    svc_name: Vec<String>,
    uuid: Vec<String>,
    svc_category: Vec<String>,
    protocol: Vec<String>,
    tcp_port_range: Vec<String>,
    udp_port_range: Vec<String>,
}

impl ModelObj for ModelSvc{

}

impl ModelSvc{

    pub fn get_svc_name(&self) -> &Vec<String>{
        &self.svc_name
    }

    pub fn get_uuid(&self) -> &Vec<String>{
        &self.uuid
    }

    pub fn get_svc_category(&self) -> &Vec<String>{
        &self.svc_category
    }

    pub fn get_svc_protocol(&self) -> &Vec<String>{
        &self.protocol
    }

    pub fn get_tcp_port_range(&self) -> &Vec<String>{
        &self.tcp_port_range
    }

    pub fn get_udp_port_range(&self) -> &Vec<String>{
        &self.udp_port_range
    }

    pub fn set_svc_name(&mut self) -> &mut Vec<String>{
        &mut self.svc_name
    }

    pub fn set_uuid(&mut self) -> &mut Vec<String>{
        &mut self.uuid
    }

    pub fn set_svc_category(&mut self) -> &mut Vec<String>{
        &mut self.svc_category
    }

    pub fn set_svc_protocol(&mut self) -> &mut Vec<String>{
        &mut self.protocol
    }

    pub fn set_tcp_port_range(&mut self) -> &mut Vec<String>{
        &mut self.tcp_port_range
    }

    pub fn set_udp_protocol(&mut self) -> &mut Vec<String>{
        &mut self.udp_port_range
    }



    pub fn new(obj: JsonObjects) -> Self{
     Self {
         deserialzed_obj: obj,
         svc_name : Vec::new(),
         uuid: Vec::new(),
         svc_category: Vec::new(),
         protocol: Vec::new(),
         tcp_port_range: Vec::new(),
         udp_port_range: Vec::new(),

     }
    }
}


pub struct ModelSvcGrp{
    deserialzed_obj: JsonObjects,
    svcgrp_name: Vec<String>,
    uuid: Vec<String>,
    member: Vec<String>,
}

impl ModelObj for ModelSvcGrp{

}

impl ModelSvcGrp{

    pub fn get_svcgrp_name(&self) -> &Vec<String>{
        &self.svcgrp_name
    }

    pub fn get_uuid(&self) -> &Vec<String>{
        &self.uuid
    }

    pub fn get_member(&self) -> &Vec<String>{
        &self.member
    }

    pub fn set_svcgrp_name(&mut self) -> &mut Vec<String>{
        &mut self.svcgrp_name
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
         svcgrp_name : Vec::new(),
         uuid: Vec::new(),
         member: Vec::new(),
     }
    }
}
