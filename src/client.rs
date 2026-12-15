/* Client.rs is the entry point of the lib for the user.
 * client.rs define an object which contain all modelized objects
 * This object facilitate the usage also of this lib
 */


//Import module/crate of the lib itself
use crate::api;
use crate::api::ApiObj;
use crate::api::firewall::addresses::Addr;
use crate::api::firewall::addresses::AddrGrp;
use crate::api::firewall::services::Svc;
use crate::api::firewall::services::SvcGrp;
use crate::config;
use crate::models;
use crate::models::ModelObj;
use crate::models::address::ModelAddr;
use crate::models::address::ModelAddrGrp;
use crate::models::policy::ModelPolicy;
use crate::models::services::ModelSvc;
use crate::models::services::ModelSvcGrp;

//The object Client
pub struct Client{
    obj_type: String, //The object to modelize
    obj_name: String, //The name of the objected wanted by the user
    version: String, //The version given by the user to request the right API endpoint
    vd: String, //The request VDOM by the user
    forti_ip: String, //The IP or the name of the Fortigate
    forti_port: u16, //The port of the Fortigate
    is_ipv6: bool, //The wanted object by the user is a specific IPv6 object ?
    pub addr: ModelAddr, //Contain the Modelized addr object
    pub addrgrp: ModelAddrGrp, //Contain the Modelized addr Group object
    pub svc: ModelSvc, //Contain the modelized Service object
    pub svcgrp: ModelSvcGrp, //Contain the modelized service group object
    pub policy: ModelPolicy, //Contain the modelized policy object
    modelized_edp: ModelizedEndpoint, //Can contain one of all Modelized objects type as the same type of ModelizedEndpoint Enum


}

/* A Enum that contain all ApiObj. It permit to simplify the ApiObj creation/management when we don't know
 * what object the lib will create when the user need to contact the Fortigate API.
 * It permit also to manage with less variable all case depending of what the object is created by the lib
 * The enum is usefull when we have a same thing but with need to handle variants cleanly
 */
enum FortiEndpoint {
    Addr(api::firewall::addresses::Addr),
    AddrGrp(api::firewall::addresses::AddrGrp),
    Svc(api::firewall::services::Svc),
    SvcGrp(api::firewall::services::SvcGrp),
    Policy(api::firewall::policies::Policy),
}


/* A Enum that contain all ModelizedObj. It permit to simplify the ModelizedObj creation/management when we don't know
 * what object the lib will create when the user will interact with it.
 * It permit also to manage with less variable weird code all case depending of what the object is created by the lib
 * The enum is usefull when we have a same thing but with need to handle variants cleanly
 */
enum ModelizedEndpoint {
    None, //Needed in some case as a default action. Sometimes without default action the compilation fail
    ModelAddr(models::address::ModelAddr),
    ModelAddrGrp(models::address::ModelAddrGrp),
    ModelSvc(models::services::ModelSvc),
    ModelSvcGrp(models::services::ModelSvcGrp),
    ModelPolicy(models::policy::ModelPolicy),
}

//Methods of Client object
impl Client{

    /* This method init the object client. Its mean it request the Fortigate api to receive objects asked by the user
     * Launch the modelization process, and the object will be ready to be manipulate easily by the user
     */
    pub fn init(&mut self){
        //This var contain the created ApiObj depending of wanted firewall object type by the user.
        let mut api_request = if &self.obj_type == "addr" {
                //Create an APIObj with the FortiEndpoint Enum
                FortiEndpoint::Addr(api::firewall::addresses::Addr::new(self.version.clone(), config::get_token(), config::build_base_url(self.forti_ip.clone(), self.forti_port), self.is_ipv6, self.obj_name.clone(),self.vd.clone()))
            }
            else if &self.obj_type == "addrGrp" {
                FortiEndpoint::AddrGrp(api::firewall::addresses::AddrGrp::new(self.version.clone(), config::get_token(), config::build_base_url(self.forti_ip.clone(), self.forti_port), self.is_ipv6, self.obj_name.clone(), self.vd.clone()))
            }
            else if &self.obj_type == "svc" {
                FortiEndpoint::Svc(api::firewall::services::Svc::new(self.version.clone(), config::get_token(), config::build_base_url(self.forti_ip.clone(), self.forti_port), self.is_ipv6, self.obj_name.clone(), self.vd.clone()))
            }
            else if &self.obj_type == "svcGrp" {
                FortiEndpoint::SvcGrp(api::firewall::services::SvcGrp::new(self.version.clone(), config::get_token(), config::build_base_url(self.forti_ip.clone(), self.forti_port), self.is_ipv6, self.obj_name.clone(), self.vd.clone()))
            }
            else if &self.obj_type == "policy" {
                FortiEndpoint::Policy(api::firewall::policies::Policy::new(self.version.clone(), config::get_token(), config::build_base_url(self.forti_ip.clone(), self.forti_port), self.is_ipv6, self.obj_name.clone(), self.vd.clone()))
            }
            else {
                return;
            };

            //Depending of the created ApiObj we build the full url to contact properly the API dynamically
            match &mut api_request{
                FortiEndpoint::Addr(addr) => addr.build_full_url(),
                FortiEndpoint::AddrGrp(addrgrp) => addrgrp.build_full_url(),
                FortiEndpoint::Svc(svc) => svc.build_full_url(),
                FortiEndpoint::SvcGrp(svcgrp) => svcgrp.build_full_url(),
                FortiEndpoint::Policy(policy) => policy.build_full_url(),
            };

            //Make the request API depending of the created ApiObj and get the raw json that contain asked firewall objects
            let api_raw_response = match &mut api_request{
                FortiEndpoint::Addr(addr) => addr.api_request(),
                FortiEndpoint::AddrGrp(addrgrp) => addrgrp.api_request(),
                FortiEndpoint::Svc(svc) => svc.api_request(),
                FortiEndpoint::SvcGrp(svcgrp) => svcgrp.api_request(),
                FortiEndpoint::Policy(policy) => policy.api_request(),
            };

            //Convert the var from Box<str> to &str
            let api_raw_response: &str = &api_raw_response;

            /*Create an object that will be temporary stored in modelized_edp
            * The modelized_edp attribute is a type of ModelizedEndpoint enum
            * With the usage of the enum, this attribute can contain any object in ModelizedEndpoint enum
            * This means you can store an object without knowing exactly which object was created.
            */
            self.modelized_edp = if &self.obj_type == "addr" {
                    ModelizedEndpoint::ModelAddr(models::address::ModelAddr::new())
                }
                else if &self.obj_type == "addrGrp" {
                    ModelizedEndpoint::ModelAddrGrp(models::address::ModelAddrGrp::new())
                }
                else if &self.obj_type == "svc" {
                    ModelizedEndpoint::ModelSvc(models::services::ModelSvc::new())
                }
                else if &self.obj_type == "svcGrp" {
                    ModelizedEndpoint::ModelSvcGrp(models::services::ModelSvcGrp::new())
                }
                else if &self.obj_type == "policy" {
                    ModelizedEndpoint::ModelPolicy(models::policy::ModelPolicy::new())
                }
                else if &self.obj_type == "none" {
                    ModelizedEndpoint::None
                }
                //When we work with enum, it need often a default action if conditions are not matched
                else {
                    return;
                };

            //Deserialize the received raw json by the fortigate API
            //Get also the error if the deserialize fail
            let deserialize_response_status = match &mut self.modelized_edp{
                ModelizedEndpoint::ModelAddr(modeladdr) => modeladdr.deserialize(api_raw_response),
                ModelizedEndpoint::ModelAddrGrp(modeladdrgrp) => modeladdrgrp.deserialize(api_raw_response),
                ModelizedEndpoint::ModelSvc(modelsvc) => modelsvc.deserialize(api_raw_response),
                ModelizedEndpoint::ModelSvcGrp(modelsvcgrp) => modelsvcgrp.deserialize(api_raw_response),
                ModelizedEndpoint::ModelPolicy(modelpolicy) => modelpolicy.deserialize(api_raw_response),
                ModelizedEndpoint::None => Ok(()),
            };

            //Depending of the modelized object in modelized_edp, we store the object in the right attribute
            match &self.modelized_edp {
                ModelizedEndpoint::ModelAddr(modeladdr) => {
                    self.addr = modeladdr.clone();
                }
                ModelizedEndpoint::ModelAddrGrp(model) => {
                    self.addrgrp = model.clone();
                }
                ModelizedEndpoint::ModelSvc(model) => {
                    self.svc = model.clone();
                }
                ModelizedEndpoint::ModelSvcGrp(model) => {
                    self.svcgrp = model.clone();
                }
                ModelizedEndpoint::ModelPolicy(model) => {
                    self.policy = model.clone();
                }
                ModelizedEndpoint::None => {}
            }




    }

    pub fn api_request(&mut self){

        let mut api_request = if &self.obj_type == "addr" {
                FortiEndpoint::Addr(api::firewall::addresses::Addr::new(self.version.clone(), config::get_token(), config::build_base_url(self.forti_ip.clone(), self.forti_port), self.is_ipv6, self.obj_name.clone(), self.vd.clone()))
            }
            else if &self.obj_type == "addrGrp" {
                FortiEndpoint::AddrGrp(api::firewall::addresses::AddrGrp::new(self.version.clone(), config::get_token(), config::build_base_url(self.forti_ip.clone(), self.forti_port), self.is_ipv6, self.obj_name.clone(), self.vd.clone()))
            }
            else if &self.obj_type == "svc" {
                FortiEndpoint::Svc(api::firewall::services::Svc::new(self.version.clone(), config::get_token(), config::build_base_url(self.forti_ip.clone(), self.forti_port), self.is_ipv6, self.obj_name.clone(), self.vd.clone()))
            }
            else if &self.obj_type == "svcGrp" {
                FortiEndpoint::SvcGrp(api::firewall::services::SvcGrp::new(self.version.clone(), config::get_token(), config::build_base_url(self.forti_ip.clone(), self.forti_port), self.is_ipv6, self.obj_name.clone(), self.vd.clone()))
            }
            else if &self.obj_type == "policy" {
                FortiEndpoint::Policy(api::firewall::policies::Policy::new(self.version.clone(), config::get_token(), config::build_base_url(self.forti_ip.clone(), self.forti_port), self.is_ipv6, self.obj_name.clone(), self.vd.clone()))
            }
            else {
                return;
            };

            let api_raw_response = match &mut api_request{
                FortiEndpoint::Addr(addr) => addr.api_request(),
                FortiEndpoint::AddrGrp(addrgrp) => addrgrp.api_request(),
                FortiEndpoint::Svc(svc) => svc.api_request(),
                FortiEndpoint::SvcGrp(svcgrp) => svcgrp.api_request(),
                FortiEndpoint::Policy(policy) => policy.api_request(),
            };

        self.modelized_edp = if &self.obj_type == "addr" {
                ModelizedEndpoint::ModelAddr(models::address::ModelAddr::new())
            }
            else if &self.obj_type == "addrGrp" {
                ModelizedEndpoint::ModelAddrGrp(models::address::ModelAddrGrp::new())
            }
            else if &self.obj_type == "svc" {
                ModelizedEndpoint::ModelSvc(models::services::ModelSvc::new())
            }
            else if &self.obj_type == "svcGrp" {
                ModelizedEndpoint::ModelSvcGrp(models::services::ModelSvcGrp::new())
            }
            else if &self.obj_type == "policy" {
                ModelizedEndpoint::ModelPolicy(models::policy::ModelPolicy::new())
            }
            else {
                return;
            };

        let api_raw_response: &str = &api_raw_response;

        //Get also the error if the deserialize fail
        let deserialize_response_status = match &mut self.modelized_edp{
            ModelizedEndpoint::ModelAddr(modeladdr) => modeladdr.deserialize(api_raw_response),
            ModelizedEndpoint::ModelAddrGrp(modeladdrgrp) => modeladdrgrp.deserialize(api_raw_response),
            ModelizedEndpoint::ModelSvc(modelsvc) => modelsvc.deserialize(api_raw_response),
            ModelizedEndpoint::ModelSvcGrp(modelsvcgrp) => modelsvcgrp.deserialize(api_raw_response),
            ModelizedEndpoint::ModelPolicy(modelpolicy) => modelpolicy.deserialize(api_raw_response),
            ModelizedEndpoint::None => Ok(()),
        };

        match &self.modelized_edp {
            ModelizedEndpoint::ModelAddr(modeladdr) => {
                self.addr = modeladdr.clone();
            }
            ModelizedEndpoint::ModelAddrGrp(modeladdrgrp) => {
                self.addrgrp = modeladdrgrp.clone();
            }
            ModelizedEndpoint::ModelSvc(modelsvc) => {
                self.svc = modelsvc.clone();
            }
            ModelizedEndpoint::ModelSvcGrp(modelsvcgrp) => {
                self.svcgrp = modelsvcgrp.clone();
            }
            ModelizedEndpoint::ModelPolicy(modelpolicy) => {
                self.policy = modelpolicy.clone();
            }
            ModelizedEndpoint::None => {}
        }

    }


    /*Fonction that handle all steps for the user to format data, check consistance and contact the API
     * to modify/create firewall objects
     */
    pub fn api_send(&mut self, field_names: &[&str]){

        //Will contain the raw body in JSON for the POST HTTP request
        let mut serialized_data = String::new();

        //We ask the right method to serialize the raw body json depending of the created modelized object
        match self.obj_type.as_str() {
            "addr" => {
                //Because of "type" is a rust keyvowrd, we use kind instead. Before to send to api we use "type" word
                if field_names[1] == "kind" {
                    field_names[1] == "type";
                }

                //Forti adress object can be multiple types. Depending of the type we handle the serialisation with right fields name
                if field_names[2] == "subnet"{
                    serialized_data = self.addr.serialize(field_names, &[&self.addr.get_name(), &self.addr.get_kind(), &self.addr.get_subnet()]);
                }

                //A remplir avec la même logique que le if ci-dessus et voir api-poc main.rs pour comprendre d'avantage
                else if field_names[2] == "geography"{

                }
                else if field_names[2] == "dynamic"{

                }
                else if field_names[2] == "fqdn"{

                }
                else if field_names[2] == "macaddr"{

                }


                //Create an ApiObj Addr to request the right url and api endpoint for firewall address object
                let mut addr_api = Addr::new(self.version.clone(), config::get_token(), config::build_base_url(self.forti_ip.clone(), self.forti_port), self.is_ipv6, self.obj_name.clone(), self.vd.clone());

                //Build the full url
                addr_api.build_full_url();
                println!("api url: {}", addr_api.get_full_url());
                println!("JSON envoyé : {}", serialized_data);

                //Send the request to the API and get the response
                let api_return = addr_api.api_send(serialized_data);
                println!("retour api send {}", api_return);
            }
            "addrGrp" => {
                serialized_data = self.addrgrp.serialize(&[&"toto", "tata"], &[&self.addrgrp.get_name()]);
                let mut addrgrp_api = AddrGrp::new(self.version.clone(), config::get_token(), config::build_base_url(self.forti_ip.clone(), self.forti_port), self.is_ipv6, self.obj_name.clone(), self.vd.clone());
                addrgrp_api.build_full_url();
                let api_return = addrgrp_api.api_send(serialized_data);
            }
            "svc" => {
                serialized_data = self.addrgrp.serialize(&[&"toto", "tata"], &[&self.svc.get_name()]);
                let mut svc_api = Svc::new(self.version.clone(), config::get_token(), config::build_base_url(self.forti_ip.clone(), self.forti_port), self.is_ipv6, self.obj_name.clone(), self.vd.clone());
                svc_api.build_full_url();
                let api_return = svc_api.api_send(serialized_data);
            }
            "svcGrp" => {
                serialized_data = self.addrgrp.serialize(&[&"toto", "tata"], &[&self.svcgrp.get_name()]);
                let mut svcgrp_api = SvcGrp::new(self.version.clone(), config::get_token(), config::build_base_url(self.forti_ip.clone(), self.forti_port), self.is_ipv6, self.obj_name.clone(), self.vd.clone());
                svcgrp_api.build_full_url();
                let api_return = svcgrp_api.api_send(serialized_data);
            }
            "policy" => {
                "toto";
            }
            _ => {
                eprintln!("Error during sending data to the API");
                std::process::exit(0);
            }
        }

    }



    //Constructor
    pub fn new(objet_type: String, version: String, vd: String, forti_ip: String, forti_port: u16) -> Self{
        Self{
            obj_type: objet_type.clone(),
            obj_name: String::from("undefined"),
            version: version,
            vd: vd,
            forti_ip: forti_ip,
            forti_port: forti_port,
            is_ipv6: false,
            addr: ModelAddr::new(),
            addrgrp: ModelAddrGrp::new(),
            svc: ModelSvc::new(),
            svcgrp: ModelSvcGrp::new(),
            policy: ModelPolicy::new(),
            /*With the enum we can init a Modelized Object dynamically depending of objet_type value
            * We use "None" as the default action if previous actions not match => It needed by rust itself
            */
            modelized_edp: match objet_type.as_str() {
                "addr" => ModelizedEndpoint::ModelAddr(models::address::ModelAddr::new()),
                "addrGrp" =>  ModelizedEndpoint::ModelAddrGrp(models::address::ModelAddrGrp::new()),
                "svc" => ModelizedEndpoint::ModelSvc(models::services::ModelSvc::new()),
                "svcGrp" => ModelizedEndpoint::ModelSvcGrp(models::services::ModelSvcGrp::new()),
                "policy" => ModelizedEndpoint::ModelPolicy(models::policy::ModelPolicy::new()),
                _ => ModelizedEndpoint::None,
            }

        }
    }
}
