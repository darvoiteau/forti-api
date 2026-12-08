use crate::api;
use crate::config;
use crate::models;
use crate::versions;

struct Client{
    obj_type: String,
    obj_name: String,
    version: String,
    vd: String,
    forti_ip: String,
    forti_port: u16,
    is_ipv6: bool,

}

impl Client{

    pub fn get_forti_obj(&self){
        let api_request = if &self.obj_type == "addr" {
                api::firewall::addresses::Addr::new(self.version.clone(), config::get_token(), config::build_base_url(self.forti_ip.clone(), self.forti_port), self.is_ipv6)
            }
            else if &self.obj_type == "addrGrp" {
                api::firewall::addresses::Addr::new(self.version.clone(), config::get_token(), config::build_base_url(self.forti_ip.clone(), self.forti_port), self.is_ipv6)
            }
            else {
                return;
            };


    }



    pub fn new(objet_type: String, obj_name: String, version: String, vd: String, forti_ip: String, forti_port: u16) -> Self{
        Self{
            obj_type: objet_type,
            obj_name: obj_name,
            version: version,
            vd: vd,
            forti_ip: forti_ip,
            forti_port: forti_port,
            is_ipv6: false,

        }
    }
}
