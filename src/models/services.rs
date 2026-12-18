use crate::models::ModelObj;

pub type JsonObject = Vec<(String, serde_json::Value)>;
pub type JsonObjects = Vec<JsonObject>;

#[derive(Clone)]
pub struct ModelSvc{
    deserialzed_obj: JsonObjects,
    name: Vec<String>,
    uuid: Vec<String>,
    category: Vec<String>, //The category of the service after the modelization process
    protocol: Vec<String>, //The protocol of  the service (IP/UDP/ICMP/...) after the modelization process
    tcp_port_range: Vec<String>, //The tcp port (or the plage port) of the service after the modelization process
    udp_port_range: Vec<String>, //The udp port (or the plage port) of the service after the modelization process
}

impl ModelObj for ModelSvc{
    fn get_deserialzed_obj(&self) -> &JsonObjects {
        &self.deserialzed_obj
    }

    fn set_desezialzed_obj(&mut self) -> &mut JsonObjects {
        &mut self.deserialzed_obj
    }

    fn set_model_attribute(&mut self) {
        let fields = &self.read_fields(&["name", "uuid", "category", "protocol", "tcp-portrange", "udp-portrange"],&self.deserialzed_obj,);

                for elem in fields {
                    self.name.push(
                        elem[0].as_str().unwrap_or("").to_string()
                    );

                    self.uuid.push(
                        elem[1].as_str().unwrap_or("").to_string()
                    );

                    self.category.push(
                        elem[2].as_str().unwrap_or("").to_string()
                    );

                    self.protocol.push(
                        elem[3].as_str().unwrap_or("").to_string()
                    );

                    self.tcp_port_range.push(
                        elem[4].as_str().unwrap_or("").to_string()
                    );

                    self.udp_port_range.push(
                        elem[5].as_str().unwrap_or("").to_string()
                    );
                }

    }
}

impl ModelSvc{

    pub fn get_name(&self) -> &Vec<String>{
        &self.name
    }

    pub fn get_uuid(&self) -> &Vec<String>{
        &self.uuid
    }

    pub fn get_category(&self) -> &Vec<String>{
        &self.category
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

    pub fn set_name(&mut self, name: Vec<String>){
        self.name = name;
    }

    pub fn set_uuid(&mut self, uuid: Vec<String>){
        self.uuid = uuid;
    }

    pub fn set_category(&mut self, category: Vec<String>){
        self.category = category;
    }

    pub fn set_protocol(&mut self, protocol: Vec<String>){
        self.protocol = protocol;
    }

    pub fn set_tcp_port_range(&mut self, tcp_port_range: Vec<String>){
        self.tcp_port_range = tcp_port_range;
    }

    pub fn set_udp_port_range(&mut self, udp_port_range: Vec<String>){
        self.udp_port_range = udp_port_range;
    }



    pub fn new() -> Self{
     Self {
         deserialzed_obj: JsonObjects::new(),
         name : Vec::new(),
         uuid: Vec::new(),
         category: Vec::new(),
         protocol: Vec::new(),
         tcp_port_range: Vec::new(),
         udp_port_range: Vec::new(),

     }
    }
}

#[derive(Clone)]
pub struct ModelSvcGrp{
    deserialzed_obj: JsonObjects,
    name: Vec<String>,
    uuid: Vec<String>,
    member: Vec<Vec<String>>,
}

impl ModelObj for ModelSvcGrp{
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

                    let members: Vec<String> = elem[2]
                        .as_array()
                        .map(|items| {
                            items.iter()
                                .filter_map(|item| item.get("name")?.as_str())
                                .map(String::from)
                                .collect()
                        })
                        .unwrap_or_default();

                    self.member.push(members);
                }

    }

}

impl ModelSvcGrp{

    pub fn get_name(&self) -> &Vec<String>{
        &self.name
    }

    pub fn get_uuid(&self) -> &Vec<String>{
        &self.uuid
    }

    pub fn get_member(&self) -> &Vec<Vec<String>>{
        &self.member
    }

    pub fn set_name(&mut self, name: Vec<String>){
        self.name = name;
    }

    pub fn set_uuid(&mut self, uuid: Vec<String>){
        self.uuid = uuid;
    }

    pub fn set_member(&mut self, member: Vec<Vec<String>>){
        self.member = member;
    }



    pub fn new() -> Self{
     Self {
         deserialzed_obj: JsonObjects::new(),
         name : Vec::new(),
         uuid: Vec::new(),
         member: Vec::new(),
     }
    }
}
