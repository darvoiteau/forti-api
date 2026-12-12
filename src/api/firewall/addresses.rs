use crate::{api::ApiObj, versions::{self, FortiOSVer, v7_4, v7_6}};

pub struct Addr {
    version: String,
    token: String,
    url: String,
    endpoint: String,
    full_url: String,
    is_ipv6: bool,
    api_obj_type: String,
    api_obj_name: String,
    vd: String,
}

//Faire un trait pour chaque type d'objet! ADDR, service, ...
//Les méthodes communes pour le trait seront la concaténation avec endpoint URL, la partie curl et peut-être la partie envoi/traitement vers les models
//Ajouter un bool en attribut pour Addr afin de savoir si c'est de l'IPv6 ou pas et éviter de faire deux objets distinct


impl ApiObj for Addr{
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


impl Addr{
    pub fn new(version: String, token: String, url: String, is_ipv6: bool, api_obj_name: String) -> Self {
        Self {
            version: version,
            token: token,
            url: url,
            endpoint: String::new(),
            full_url: String::new(),
            is_ipv6: is_ipv6,
            api_obj_type: String::from("addr"),
            api_obj_name: api_obj_name,
            vd: String::new(),
        }
    }
}



pub struct AddrGrp{
    version: String,
    token: String,
    url: String,
    endpoint: String,
    full_url: String,
    is_ipv6: bool,
    api_obj_type: String,
    api_obj_name: String,
    vd: String,
}

impl ApiObj for AddrGrp{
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

impl AddrGrp{
    pub fn new(version: String, token: String, url: String, is_ipv6: bool, api_obj_name: String) -> Self {
        Self {
            version: version,
            token: token,
            url: url,
            endpoint: String::new(),
            full_url: String::new(),
            is_ipv6: is_ipv6,
            api_obj_type: String::from("addrGrp"),
            api_obj_name: api_obj_name,
            vd: String::new(),
        }
    }
}
