use crate::models::ModelObj;

pub type JsonObject = Vec<(String, serde_json::Value)>;
pub type JsonObjects = Vec<JsonObject>;

pub struct ModelPolicy{
    deserialzed_obj: JsonObjects,
    policy_id: u16,
    policy_name: Vec<String>,
    uuid: Vec<String>,
    src_itf: Vec<String>,
    dst_itf: Vec<String>,
    action: Vec<String>,
    src_addr: Vec<String>,
    src_addr6: Vec<String>,
    dst_addr: Vec<String>,
    dst_addr6: Vec<String>,
    dst_service: Vec<String>,
    policy_expiry: Vec<String>,
    policy_expiry_date_utc: Vec<String>,
    auto_asic_offload: Vec<String>,
    logtraffic: Vec<String>,
    nat: Vec<String>,
    tcp_mss_receiver: u16,
    tcp_mss_sender: u16,

}

impl ModelObj for ModelPolicy{

}

impl ModelPolicy{

    pub fn get_policy_id(&self) -> &u16{
        &self.policy_id
    }

    pub fn get_policy_name(&self) -> &Vec<String>{
        &self.policy_name
    }

    pub fn get_uuid(&self) -> &Vec<String>{
        &self.uuid
    }

    pub fn get_src_itf(&self) -> &Vec<String>{
        &self.src_itf
    }

    pub fn get_dst_itf(&self) -> &Vec<String>{
        &self.dst_itf
    }

    pub fn get_action(&self) -> &Vec<String>{
        &self.action
    }

    pub fn get_src_addr(&self) -> &Vec<String>{
        &self.src_addr
    }

    pub fn get_src_addr6(&self) -> &Vec<String>{
        &self.src_addr6
    }

    pub fn get_dst_addr(&self) -> &Vec<String>{
        &self.dst_addr
    }

    pub fn get_dst_addr6(&self) -> &Vec<String>{
        &self.dst_addr6
    }

    pub fn get_dst_svc(&self) -> &Vec<String>{
        &self.dst_service
    }

    pub fn get_policy_expiry(&self) -> &Vec<String>{
        &self.policy_expiry
    }

    pub fn get_policy_expiry_date_utc(&self) -> &Vec<String>{
        &self.policy_expiry_date_utc
    }

    pub fn get_auto_asic_offload(&self) -> &Vec<String>{
        &self.auto_asic_offload
    }

    pub fn get_logtraffic(&self) -> &Vec<String>{
        &self.logtraffic
    }

    pub fn get_nat(&self) -> &Vec<String>{
        &self.nat
    }

    pub fn get_tcp_mss_receiver(&self) -> &u16{
        &self.tcp_mss_receiver
    }

    pub fn get_tcp_mss_sender(&self) -> &u16{
        &self.tcp_mss_sender
    }

    pub fn set_policy_id(&mut self) -> &mut u16{
        &mut self.policy_id
    }

    pub fn set_policy_name(&mut self) -> &mut Vec<String>{
        &mut self.policy_name
    }

    pub fn set_uuid(&mut self) -> &mut Vec<String>{
        &mut self.uuid
    }

    pub fn set_src_itf(&mut self) -> &mut Vec<String>{
        &mut self.src_itf
    }

    pub fn set_dst_itf(&mut self) -> &mut Vec<String>{
        &mut self.dst_itf
    }

    pub fn set_action(&mut self) -> &mut Vec<String>{
        &mut self.action
    }

    pub fn set_src_addr(&mut self) -> &mut Vec<String>{
        &mut self.src_addr
    }

    pub fn set_src_addr6(&mut self) -> &mut Vec<String>{
        &mut self.src_addr6
    }

    pub fn set_dst_addr(&mut self) -> &mut Vec<String>{
        &mut self.dst_addr
    }

    pub fn set_dst_addr6(&mut self) -> &mut Vec<String>{
        &mut self.dst_addr6
    }

    pub fn set_dst_service(&mut self) -> &mut Vec<String>{
        &mut self.dst_service
    }

    pub fn set_policy_expiry(&mut self) -> &mut Vec<String>{
        &mut self.policy_expiry
    }

    pub fn set_policy_expiry_date_utc(&mut self) -> &mut Vec<String>{
        &mut self.policy_expiry_date_utc
    }

    pub fn set_auto_asic_offload(&mut self) -> &mut Vec<String>{
        &mut self.auto_asic_offload
    }

    pub fn set_logtraffic(&mut self) -> &mut Vec<String>{
        &mut self.logtraffic
    }

    pub fn set_nat(&mut self) -> &mut Vec<String>{
        &mut self.nat
    }

    pub fn set_tcp_mss_receiver(&mut self) -> &mut u16{
        &mut self.tcp_mss_receiver
    }

    pub fn set_tcp_mss_sender(&mut self) -> &mut u16{
        &mut self.tcp_mss_sender
    }

    pub fn new(obj: JsonObjects) -> Self{
     Self {
         deserialzed_obj: obj,
         policy_id: 0,
         policy_name : Vec::new(),
         uuid: Vec::new(),
         src_itf: Vec::new(),
         dst_itf: Vec::new(),
         action: Vec::new(),
         src_addr: Vec::new(),
         src_addr6: Vec::new(),
         dst_addr: Vec::new(),
         dst_addr6: Vec::new(),
         dst_service: Vec::new(),
         policy_expiry: Vec::new(),
         policy_expiry_date_utc: Vec::new(),
         auto_asic_offload: Vec::new(),
         logtraffic: Vec::new(),
         nat: Vec::new(),
         tcp_mss_receiver: 0,
         tcp_mss_sender: 0,
     }
    }
}
