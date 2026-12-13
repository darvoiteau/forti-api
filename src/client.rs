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

pub struct Client{
    obj_type: String,
    obj_name: String,
    version: String,
    vd: String,
    forti_ip: String,
    forti_port: u16,
    is_ipv6: bool,
    pub addr: ModelAddr,
    pub addrgrp: ModelAddrGrp,
    pub svc: ModelSvc,
    pub svcgrp: ModelSvcGrp,
    pub policy: ModelPolicy,
    modelized_edp: ModelizedEndpoint,


}

enum FortiEndpoint {
    Addr(api::firewall::addresses::Addr),
    AddrGrp(api::firewall::addresses::AddrGrp),
    Svc(api::firewall::services::Svc), // adapte le chemin selon ton module
    SvcGrp(api::firewall::services::SvcGrp),
    Policy(api::firewall::policies::Policy),
}

enum ModelizedEndpoint {
    None,
    ModelAddr(models::address::ModelAddr),
    ModelAddrGrp(models::address::ModelAddrGrp),
    ModelSvc(models::services::ModelSvc),
    ModelSvcGrp(models::services::ModelSvcGrp),
    ModelPolicy(models::policy::ModelPolicy),
}

impl Client{

    pub fn init(&mut self){
        let mut api_request = if &self.obj_type == "addr" {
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

            match &mut api_request{
                FortiEndpoint::Addr(addr) => addr.build_full_url(),
                FortiEndpoint::AddrGrp(addrgrp) => addrgrp.build_full_url(),
                FortiEndpoint::Svc(svc) => svc.build_full_url(),
                FortiEndpoint::SvcGrp(svcgrp) => svcgrp.build_full_url(),
                FortiEndpoint::Policy(policy) => policy.build_full_url(),
            };

            let mut api_raw_response = match &mut api_request{
                FortiEndpoint::Addr(addr) => addr.api_request(),
                FortiEndpoint::AddrGrp(addrgrp) => addrgrp.api_request(),
                FortiEndpoint::Svc(svc) => svc.api_request(),
                FortiEndpoint::SvcGrp(svcgrp) => svcgrp.api_request(),
                FortiEndpoint::Policy(policy) => policy.api_request(),
            };

            let api_raw_response: &str = &api_raw_response;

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
                else {
                    return;
                };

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


    pub fn api_send(&mut self, field_names: &[&str]){

        let mut serialized_data = String::new();
        match self.obj_type.as_str() {
            "addr" => {
                if field_names[1] == "kind" {
                    field_names[1] == "type";
                }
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


                let mut addr_api = Addr::new(self.version.clone(), config::get_token(), config::build_base_url(self.forti_ip.clone(), self.forti_port), self.is_ipv6, self.obj_name.clone(), self.vd.clone());
                addr_api.build_full_url();
                println!("api url: {}", addr_api.get_full_url());
                println!("JSON envoyé : {}", serialized_data);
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
