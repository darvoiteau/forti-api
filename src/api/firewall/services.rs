use crate::{api::ApiObj, versions::{self, FortiOSVer, v7_4, v7_6}};

 pub struct Svc{
    version: String,
    token: String,
    url: String,
    endpoint: String,
    full_url: String,
    api_obj_type: String,
    is_ipv6: bool,
    api_obj_name: String,
    vd: String,
}

impl ApiObj for Svc{
    fn get_url(&self) -> &String {
        &self.url
    }

    fn get_endpoint(&mut self) -> &mut String {
        &mut self.endpoint
    }

    fn get_version(&self) -> &String {
        &self.version
    }

    fn get_full_url(&self) -> &String {
        &self.full_url
    }

    fn get_api_obj_type(&self) -> &String {
        &self.api_obj_type
    }

    fn get_api_obj_name(&self) -> &String {
        &self.api_obj_name
    }

    fn get_is_ipv6(&self) -> &bool {
        &self.is_ipv6
    }

    fn get_vd(&self) -> &String{
        &self.vd
    }

    fn set_full_url(&mut self, url: String){
        self.full_url = url;
    }
}

impl Svc{
    pub fn new(version: String, token: String, url: String, is_ipv6: bool, api_obj_name: String) -> Self {
        Self {
            version: version,
            token: token,
            url: url,
            endpoint: String::new(),
            full_url: String::new(),
            api_obj_type: String::from("svc"),
            is_ipv6: is_ipv6,
            api_obj_name: api_obj_name,
            vd: String::new(),
        }
    }
}



pub struct SvcGrp{
    version: String,
    token: String,
    url: String,
    endpoint: String,
    full_url: String,
    api_obj_type: String,
    is_ipv6: bool,
    api_obj_name: String,
    vd: String,
}

impl ApiObj for SvcGrp{
    fn get_url(&self) -> &String {
        &self.url
    }

    fn get_endpoint(&mut self) -> &mut String {
        &mut self.endpoint
    }

    fn get_version(&self) -> &String {
        &self.version
    }

    fn get_full_url(&self) -> &String {
        &self.full_url
    }

    fn get_api_obj_type(&self) -> &String {
        &self.api_obj_type
    }

    fn get_api_obj_name(&self) -> &String {
        &self.api_obj_name
    }

    fn get_is_ipv6(&self) -> &bool {
        &self.is_ipv6
    }

    fn get_vd(&self) -> &String{
        &self.vd
    }

    fn set_full_url(&mut self, url: String){
        self.full_url = url;
    }
}

impl SvcGrp{
    pub fn new(version: String, token: String, url: String, is_ipv6: bool, api_obj_name: String) -> Self {
        Self {
            version: version,
            token: token,
            url: url,
            endpoint: String::new(),
            full_url: String::new(),
            api_obj_type: String::from("svcGrp"),
            api_obj_name: api_obj_name,
            is_ipv6: is_ipv6,
            vd: String::new(),
        }
    }
}
