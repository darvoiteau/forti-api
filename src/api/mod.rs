/* Mod.rs is a main file of the api folder. It contain the main trait that API objects derive
 * ApiObj is the name of this main Trait. Objects that derives of this Trait are in this folder and sub-folder (api)
 * Objects of ApiObj are objects directly used to interact with the Fortigate API
 */

use curl::easy::{Easy, List};
use std::io::Read;

//Import module/crate of the lib itself
use crate::config;
use crate::versions::{FortiOSVer, v7_4, v7_6};
pub mod firewall;

//The main Trait
pub trait ApiObj {

    fn get_url(&self) -> &String; //Get the base url of the object. base url: https://<forti-ip/name>+port
    fn get_endpoint(&mut self) -> &mut String; //Return the api endpoint configured for this object before api interaction
    fn get_version(&self) -> &String; //Get the major firmware version to interact with the right api forti version
    fn get_full_url(&self) -> &String; //Get the full url (base url + endpoint api) => full url  to contact the API
    fn get_api_obj_type(&self) -> &String; //Get the type of object (addr, addrGroup, policy, ...) => It permit to detect the adapted api endpoint
    fn get_api_obj_name(&self) -> &String; //The name of the object to request to API. Empty => All objects type defined by "api_obj_name" value will be displayed by the forti APU
    fn get_is_ipv6(&self) -> &bool; //If its true, we request the equivalent objects in IPv6 to the API (ex: address => address6)
    fn get_vd(&self) -> &String; //Get the VDOM to request
    fn set_full_url(&mut self, url: String); //Set the full_url attribute of objects

    //Build the full url with the object attributes to interact correctly with the Fortigate API
    fn build_full_url(&mut self){
        //This if block build the full api url depending of v7.4 fortigate firmware
        if self.get_version() == "v7.4"{
            //Create a object related to v7.4 Fortigate firmware that derive of Trait "FortiOSVer"
            let firmware_7_4 = v7_4::v7_4_endpoint::new();
            //This if block build the full api url depending of requested object type (address, policy, service,...)
            if self.get_api_obj_type() == "addr"{
                //Get the endpoint api depending of IPv4 or IPv6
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

        //This else if block build the full api url depending of v7.6 fortigate firmware
        else if self.get_version() == "v7.6"{
            //Create a object related to v7.6 Fortigate firmware that derive of Trait "FortiOSVer"
            let firmware_7_6 = v7_6::v7_6_endpoint::new();
            //This if block build the full api url depending of requested object type (address, policy, service,...)
            if self.get_api_obj_type() == "addr"{
                //Get the endpoint api depending of IPv4 or IPv6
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
        //Create a full_url var that stock the full api url
        let mut full_url = self.get_url().to_owned() + self.get_endpoint();
        println!("avant formattage url full {}", self.get_endpoint());

            /* By default the api_obj_name is init as "undefined", if the user do not modify the attribute
            *its mean the user want to display all object of a same type.
            * If the attribute is modified, the following if block modify
            * the full api url to display the wanted object only
            */
            if self.get_api_obj_name() != "undefined" {
                full_url += "/";
                full_url += self.get_api_obj_name();
            }

            /* By default the vd attribute is init as "none", if the user do not modify the attribute its mean
             * the user do not wand to specify the VDOM
             * If the attribute is modified, the following if block modify the full api url
             * to request the right VDOM
             */
            if self.get_vd() != "none"{
                full_url += "?vdom=";
                full_url += self.get_vd();
            }

            //Once the full_url var is correctly configured, we set the full_url attribute with this var
            self.set_full_url(full_url);
    }

    //This fonction is used to get firewall objects from the Fortigate Api
    fn api_request(&mut self, forti_api_token: &String) -> Box<str>{
        //The Vec that will contain the response of the API
        let mut api_response = Vec::new();

        //The Curl Object that will contain HTTP parameters + the URL to make a HTTP GET request to the API
        let mut api_request = Easy::new();

        //Set the Curl object url attribute with the ApiObj full_url attribute
        api_request.url(self.get_full_url().as_str()).unwrap();
        println!("url {}", self.get_full_url());

        let auth_param = "Authorization: Bearer ".to_owned() + forti_api_token.as_str();
        //Create a list that will contain HTTP parameters
        let mut header = List::new();

        //Add to the list application/json header
        header.append("Accept: application/json").unwrap();
        //Add to the list the header for authentification by token
        header.append(&auth_param).unwrap();

        //Configure the Curl object header with the previous list of headers
        api_request.http_headers(header).unwrap();

        //Part of the code that run configured Curl object, contact the API, and get the API response
        let mut transfer = api_request.transfer();
        transfer.write_function(|data| {
            api_response.extend_from_slice(data);
            Ok(data.len())
        }).unwrap();
        transfer.perform().unwrap();

        //We drop transfer to avoid api response reading issue due to a long lifetime of transfer var
        drop(transfer);

        //Get the api response in the body var
        let body = String::from_utf8_lossy(&api_response).into_owned();

        /*Return the api response in Box<str> => One of the easier an safer way to return an str
        * Normally an &str cannot be returned easily because the function not own it
        * and the lifetime is longer than the function running
        */
        body.into_boxed_str()
    }

    //This fonction is used to modify/create firewall objects with the Fortigate Api interactions
    fn api_send(&mut self, data_serialized: String, forti_api_token: &String, http_method: &str) -> Box<str>{
        let mut api_response = Vec::new();
        let mut api_request = Easy::new();

        /* the data_serialized var contain objects (body in JSON) that will be modified/created.
         * It will be send to the Fortigate API
         * We encode this var as bytes to be send on the network
         */
        let mut data_serialized = data_serialized.as_bytes();

        println!("passe par api send! {}", self.get_full_url());

        api_request.url(self.get_full_url().as_str()).unwrap();

        match http_method {
                "POST" => api_request.post(true).unwrap(),
                "PUT" => api_request.custom_request("PUT").unwrap(),
                "DELETE" => api_request.custom_request("DELETE").unwrap(),
                _ => panic!("HTTP method not supported"),
            };

        //Enable the POST method for the Curl Object
        //api_request.post(true).unwrap();

        //Give the body POST request size to the Curl object
        api_request.post_field_size(data_serialized.len() as u64).unwrap();

        let auth_param = "Authorization: Bearer ".to_owned() + forti_api_token.as_str();
        let mut header = List::new();
        header.append("Accept: application/json").unwrap();
        header.append("Content-Type: application/json").unwrap();
        header.append(&auth_param).unwrap();
        api_request.http_headers(header).unwrap();

        //Part of the code that run configured Curl object, contact the API with wanted objects to modify/create
        let mut transfer = api_request.transfer();
        transfer.read_function(|buf| {
                Ok(data_serialized.read(buf).unwrap_or(0))
            }).unwrap();

        //Part of the code that get the API response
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
