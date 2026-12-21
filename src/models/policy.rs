use crate::models::ModelObj;

pub type JsonObject = Vec<(String, serde_json::Value)>;
pub type JsonObjects = Vec<JsonObject>;

#[derive(Clone)]
pub struct ModelPolicy{
    deserialzed_obj: JsonObjects,
    id: Vec<u16>, //The id of the FW Policy after modelization process
    name: Vec<String>,
    uuid: Vec<String>,
    src_itf: Vec<Vec<String>>, //The src itf of the FW Policy after modelization process
    dst_itf: Vec<Vec<String>>, //The dst itf of the FW Policy after modelization process
    action: Vec<String>, //The policy action after modelization process
    src_addr: Vec<Vec<String>>, //The src addr of the FW Policy after modelization process
    src_addr6: Vec<Vec<String>>, //The src addr6 of the FW Policy after modelization process
    dst_addr: Vec<Vec<String>>, //The dst addr of the FW Policy after modelization process
    dst_addr6: Vec<Vec<String>>, //The dst addr6 of the FW Policy after modelization process
    dst_service: Vec<Vec<String>>, //The name of services in the FW Policy after modelization process
    schedule: Vec<String>,
    policy_expiry: Vec<String>, //Determine if the policy can expire after modelization process
    policy_expiry_date_utc: Vec<String>, //Determine the expiration date of the policy
    auto_asic_offload: Vec<String>, //Determine if the asic offload is enabled or not on the policy
    logtraffic: Vec<String>, //Determine le logtraffic level after modelization process
    nat: Vec<String>, //Determine if the policy nat or not
    tcp_mss_receiver: Vec<u16>, //The mss receiver of the policy after modelization process
    tcp_mss_sender: Vec<u16>, //The mss sender of the policy after modelization process

}

impl ModelObj for ModelPolicy{
    fn get_deserialzed_obj(&self) -> &JsonObjects {
        &self.deserialzed_obj
    }

    fn set_desezialzed_obj(&mut self) -> &mut JsonObjects {
        &mut self.deserialzed_obj
    }

    fn set_model_attribute(&mut self) {
        let fields = &self.read_fields(&["policyid", "name", "uuid", "srcintf", "dstintf", "action", "srcaddr", "srcaddr6", "dstaddr", "dstaddr6", "service", "schedule", "policy-expiry", "policy-expiry-date-utc", "auto-asic-offload", "logtraffic", "nat", "tcp-mss-receiver", "tcp-mss-sender"],&self.deserialzed_obj,);

                for elem in fields {
                    println!("Champ reçu : {:?}", elem[0]);
                    println!("Valeur convertie : {:?}", elem[0].as_str());

                    //Push the data in the vector object attribute with a direct convertion in u16 and error handling
                    self.id.push(elem[0].as_u64().expect("invalid firewall policy id") as u16);

                    self.name.push(
                        elem[1].as_str().unwrap_or("").to_string()
                    );

                    self.uuid.push(
                        elem[2].as_str().unwrap_or("").to_string()
                    );

                    let src_intf: Vec<String> = elem[3]
                        .as_array()
                        .map(|items| {
                            items.iter()
                                .filter_map(|item| item.get("name")?.as_str())
                                .map(String::from)
                                .collect()
                        })
                        .unwrap_or_default();

                    self.src_itf.push(src_intf);

                    let dst_intf: Vec<String> = elem[4]
                        .as_array()
                        .map(|items| {
                            items.iter()
                                .filter_map(|item| item.get("name")?.as_str())
                                .map(String::from)
                                .collect()
                        })
                        .unwrap_or_default();

                    self.dst_itf.push(dst_intf);

                    self.action.push(
                        elem[5].as_str().unwrap_or("").to_string()
                    );

                    let src_addr: Vec<String> = elem[6]
                        .as_array()
                        .map(|items| {
                            items.iter()
                                .filter_map(|item| item.get("name")?.as_str())
                                .map(String::from)
                                .collect()
                        })
                        .unwrap_or_default();

                    self.src_addr.push(src_addr);

                    let src_addr6: Vec<String> = elem[7]
                        .as_array()
                        .map(|items| {
                            items.iter()
                                .filter_map(|item| item.get("name")?.as_str())
                                .map(String::from)
                                .collect()
                        })
                        .unwrap_or_default();

                    self.src_addr6.push(src_addr6);


                    let dst_addr: Vec<String> = elem[8]
                        .as_array()
                        .map(|items| {
                            items.iter()
                                .filter_map(|item| item.get("name")?.as_str())
                                .map(String::from)
                                .collect()
                        })
                        .unwrap_or_default();

                    self.dst_addr.push(dst_addr);

                    let dst_addr6: Vec<String> = elem[9]
                        .as_array()
                        .map(|items| {
                            items.iter()
                                .filter_map(|item| item.get("name")?.as_str())
                                .map(String::from)
                                .collect()
                        })
                        .unwrap_or_default();

                    self.dst_addr6.push(dst_addr6);

                    let svc: Vec<String> = elem[10]
                        .as_array()
                        .map(|items| {
                            items.iter()
                                .filter_map(|item| item.get("service")?.as_str())
                                .map(String::from)
                                .collect()
                        })
                        .unwrap_or_default();

                    self.dst_service.push(svc);

                    self.schedule.push(
                        elem[11].as_str().unwrap_or("").to_string()
                    );

                    self.policy_expiry.push(
                        elem[12].as_str().unwrap_or("").to_string()
                    );

                    self.policy_expiry_date_utc.push(
                        elem[13].as_str().unwrap_or("").to_string()
                    );

                    self.auto_asic_offload.push(
                        elem[14].as_str().unwrap_or("").to_string()
                    );

                    self.logtraffic.push(
                        elem[15].as_str().unwrap_or("").to_string()
                    );

                    self.nat.push(
                        elem[16].as_str().unwrap_or("").to_string()
                    );

                    self.tcp_mss_receiver.push(elem[17].as_u64().expect("tcp mss receiver value in the firewall policy") as u16);

                    self.tcp_mss_sender.push(elem[18].as_u64().expect("tcp mss sender value in the firewall policy") as u16);

                }

    }
}

impl ModelPolicy{

    pub fn get_id(&self) -> &Vec<u16>{
        &self.id
    }

    pub fn get_name(&self) -> &Vec<String>{
        &self.name
    }

    pub fn get_uuid(&self) -> &Vec<String>{
        &self.uuid
    }

    pub fn get_src_itf(&self) -> &Vec<Vec<String>>{
        &self.src_itf
    }

    pub fn get_dst_itf(&self) -> &Vec<Vec<String>>{
        &self.dst_itf
    }

    pub fn get_action(&self) -> &Vec<String>{
        &self.action
    }

    pub fn get_src_addr(&self) -> &Vec<Vec<String>>{
        &self.src_addr
    }

    pub fn get_src_addr6(&self) -> &Vec<Vec<String>>{
        &self.src_addr6
    }

    pub fn get_dst_addr(&self) -> &Vec<Vec<String>>{
        &self.dst_addr
    }

    pub fn get_dst_addr6(&self) -> &Vec<Vec<String>>{
        &self.dst_addr6
    }

    pub fn get_dst_svc(&self) -> &Vec<Vec<String>>{
        &self.dst_service
    }

    pub fn get_schedule(&self) -> &Vec<String>{
        &self.schedule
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

    pub fn get_tcp_mss_receiver(&self) -> &Vec<u16>{
        &self.tcp_mss_receiver
    }

    pub fn get_tcp_mss_sender(&self) -> &Vec<u16>{
        &self.tcp_mss_sender
    }

    pub fn set_id(&mut self) -> &mut Vec<u16>{
        &mut self.id
    }

    pub fn set_name(&mut self, name: Vec<String>){
        self.name = name;
    }

    pub fn set_uuid(&mut self, uuid: Vec<String>){
        self.uuid = uuid;
    }

    pub fn set_src_itf(&mut self, src_itf: Vec<Vec<String>>){
        self.src_itf = src_itf;
    }

    pub fn set_dst_itf(&mut self, dst_itf: Vec<Vec<String>>){
        self.dst_itf = dst_itf;
    }

    pub fn set_action(&mut self, action: Vec<String>){
        self.action = action;
    }

    pub fn set_src_addr(&mut self, src_addr: Vec<Vec<String>>){
        self.src_addr = src_addr;
    }

    pub fn set_src_addr6(&mut self, src_addr6: Vec<Vec<String>>){
        self.src_addr6 = src_addr6;
    }

    pub fn set_dst_addr(&mut self, dst_addr: Vec<Vec<String>>){
        self.dst_addr = dst_addr;
    }

    pub fn set_dst_addr6(&mut self, dst_addr6: Vec<Vec<String>>){
        self.dst_addr6 = dst_addr6;
    }

    pub fn set_dst_service(&mut self, dst_service: Vec<Vec<String>>){
        self.dst_service = dst_service;
    }

    pub fn set_schedule(&mut self, schedule: Vec<String>){
        self.schedule = schedule;
    }

    pub fn set_policy_expiry(&mut self, policy_expiry: Vec<String>){
        self.policy_expiry = policy_expiry;
    }

    pub fn set_policy_expiry_date_utc(&mut self, policy_expiry_date_utc: Vec<String>){
        self.policy_expiry_date_utc = policy_expiry_date_utc;
    }

    pub fn set_auto_asic_offload(&mut self, auto_asic_offload: Vec<String>){
        self.auto_asic_offload = auto_asic_offload;
    }

    pub fn set_logtraffic(&mut self, logtraffic: Vec<String>){
        self.logtraffic = logtraffic;
    }

    pub fn set_nat(&mut self, nat: Vec<String>){
        self.nat = nat;
    }

    pub fn set_tcp_mss_receiver(&mut self, tcp_mss_receiver: Vec<u16>){
        self.tcp_mss_receiver = tcp_mss_receiver;
    }

    pub fn set_tcp_mss_sender(&mut self, tcp_mss_sender: Vec<u16>){
        self.tcp_mss_sender = tcp_mss_sender;
    }

    pub fn new() -> Self{
     Self {
         deserialzed_obj: JsonObjects::new(),
         id: Vec::new(),
         name : Vec::new(),
         uuid: Vec::new(),
         src_itf: Vec::new(),
         dst_itf: Vec::new(),
         action: Vec::new(),
         src_addr: Vec::new(),
         src_addr6: Vec::new(),
         dst_addr: Vec::new(),
         dst_addr6: Vec::new(),
         dst_service: Vec::new(),
         schedule: Vec::new(),
         policy_expiry: Vec::new(),
         policy_expiry_date_utc: Vec::new(),
         auto_asic_offload: Vec::new(),
         logtraffic: Vec::new(),
         nat: Vec::new(),
         tcp_mss_receiver: Vec::new(),
         tcp_mss_sender: Vec::new(),
     }
    }
}
