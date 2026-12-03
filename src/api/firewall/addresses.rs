use crate::versions::{self, FortiOSVer};

pub struct Addr {
    version: String,
    token: String,
    url: String,
    endpoint: String,
    full_url: String,
}

//Faire un trait pour chaque type d'objet! ADDR, service, ...
//Les méthodes communes pour le trait seront la concaténation avec endpoint URL, la partie curl et peut-être la partie envoi/traitement vers les models
//Ajouter un bool en attribut pour Addr afin de savoir si c'est de l'IPv6 ou pas et éviter de faire deux objets distinct

impl Addr{
    pub fn get_specific_addr_obj(&mut self) -> String{
        if &self.version == "v7.4"{
           self.endpoint = versions::v7_4::v7_4_endpoint::get_addr_endpoint();
        }
        else if &self.version == "v7.6"{
            self.endpoint = versions::v7_6::v7_6_endpoint::get_addr_endpoint();
        }
        else {
            eprintln!("Error: The given version number is not in a supported format or not supported");
            std::process::exit(1);
        }
        "toto".to_string()


    }

    pub fn new(version: String, token: String, url: String) -> Self {
        Self {
            version: version,
            token: token,
            url: url,
            endpoint: String::new(),
            full_url: String::new(),
        }
    }
}
