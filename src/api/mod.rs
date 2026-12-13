use curl::easy::{Easy, List};
use std::io::Read;

use crate::config;
use crate::versions::{FortiOSVer, v7_4, v7_6};
pub mod firewall;

pub trait ApiObj {

    fn get_url(&self) -> &String;
    fn get_endpoint(&mut self) -> &mut String;
    fn get_version(&self) -> &String;
    fn get_full_url(&self) -> &String;
    fn get_api_obj_type(&self) -> &String;
    fn get_api_obj_name(&self) -> &String;
    fn get_is_ipv6(&self) -> &bool;
    fn get_vd(&self) -> &String;
    fn set_full_url(&mut self, url: String);
    fn build_full_url(&mut self){

        if self.get_version() == "v7.4"{
            let firmware_7_4 = v7_4::v7_4_endpoint::new();
            if self.get_api_obj_type() == "addr"{
                if self.get_is_ipv6() == &false{
                    *self.get_endpoint() = firmware_7_4.get_addr_endpoint();
                }
                else if self.get_is_ipv6() == &true{
                    *self.get_endpoint() = firmware_7_4.get_addr6_endpoint();
                }

            }
            else if self.get_api_obj_type() == "addrGrp"{
                if self.get_is_ipv6() == &true {
                    *self.get_endpoint() = firmware_7_4.get_addrgrp6_endpoint();
                }
                else if self.get_is_ipv6() == &false {
                    *self.get_endpoint() = firmware_7_4.get_addrgrp_endpoint();
                }

            }
            else if self.get_api_obj_type() == "policy"{
                *self.get_endpoint() = firmware_7_4.get_policy_endpoint();
            }
            else if self.get_api_obj_type() == "svc"{
                *self.get_endpoint() = firmware_7_4.get_svc_endpoint();
            }
            else if self.get_api_obj_type() == "svcGrp"{
                *self.get_endpoint() = firmware_7_4.get_svcgrp_endpoint();
            }

        }


        else if self.get_version() == "v7.6"{
            let firmware_7_6 = v7_6::v7_6_endpoint::new();
            if self.get_api_obj_type() == "addr"{
                if self.get_is_ipv6() == &false{
                    *self.get_endpoint() = firmware_7_6.get_addr_endpoint();
                }
                else if self.get_is_ipv6() == &true{
                    *self.get_endpoint() = firmware_7_6.get_addr6_endpoint();
                }

            }
            else if self.get_api_obj_type() == "addrGrp"{
                if self.get_is_ipv6() == &true {
                    *self.get_endpoint() = firmware_7_6.get_addrgrp6_endpoint();
                }
                else if self.get_is_ipv6() == &false {
                    *self.get_endpoint() = firmware_7_6.get_addrgrp_endpoint();
                }

            }
            else if self.get_api_obj_type() == "policy"{
                *self.get_endpoint() = firmware_7_6.get_policy_endpoint();
            }
            else if self.get_api_obj_type() == "svc"{
                *self.get_endpoint() = firmware_7_6.get_svc_endpoint();
            }
            else if self.get_api_obj_type() == "svcGrp"{
                *self.get_endpoint() = firmware_7_6.get_svcgrp_endpoint();
            }
        }
        else {
            eprintln!("Error: The given version number is not in a supported format or not supported");
            std::process::exit(1);
        }
        let mut full_url = self.get_url().to_owned() + self.get_endpoint();
        println!("avant formattage url full {}", self.get_endpoint());

            if self.get_api_obj_name() != "undefined" {
                full_url += "/";
                full_url += self.get_api_obj_type();
            }

            if self.get_vd() != "none"{
                full_url += "?vdom=";
                full_url += self.get_vd();
            }

            self.set_full_url(full_url);
    }

    fn api_request(&mut self) -> Box<str>{
        let mut api_response = Vec::new();
        let mut api_request = Easy::new();

        api_request.url(self.get_full_url().as_str()).unwrap();
        println!("url {}", self.get_full_url());

        let auth_param = "Authorization: Bearer ".to_owned() + config::get_token().as_str();
        let mut header = List::new();
        header.append("Accept: application/json").unwrap();
        header.append(&auth_param).unwrap();
        api_request.http_headers(header).unwrap();

        let mut transfer = api_request.transfer();
        transfer.write_function(|data| {
            api_response.extend_from_slice(data);
            Ok(data.len())
        }).unwrap();
        transfer.perform().unwrap();
        drop(transfer);

        let body = String::from_utf8_lossy(&api_response).into_owned();

        body.into_boxed_str()

    }

    fn api_send(&mut self, data_serialized: String) -> Box<str>{
        let mut api_response = Vec::new();
        let mut api_request = Easy::new();
        let mut data_serialized = data_serialized.as_bytes();

        println!("passe par api send!");

        api_request.url(self.get_full_url().as_str()).unwrap();
        api_request.post(true).unwrap();
        api_request.post_field_size(data_serialized.len() as u64).unwrap();

        let auth_param = "Authorization: Bearer ".to_owned() + config::get_token().as_str();
        let mut header = List::new();
        header.append("Accept: application/json").unwrap();
        header.append("Content-Type: application/json").unwrap();
        header.append(&auth_param).unwrap();
        api_request.http_headers(header).unwrap();

        let mut transfer = api_request.transfer();
        transfer.read_function(|buf| {
                Ok(data_serialized.read(buf).unwrap_or(0))
            }).unwrap();


        transfer.write_function(|data| {
                api_response.extend_from_slice(data);
                Ok(data.len())
            }).unwrap();

         transfer.perform().unwrap();
         drop(transfer);

        let body = String::from_utf8_lossy(&api_response).into_owned();

        body.into_boxed_str()

    }

}
