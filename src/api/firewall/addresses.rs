//Use crate to load the main Trait APiObj in mod.rs file
use crate::api::ApiObj;

/*Attributes of Addr object, a derivation of APIObj Trait.
*It cover needed configuration to read/create/modify fortigate addresses objects via API.
*/
#[allow(dead_code)]
pub struct Addr {
    version: String, //major firmware version to interact with the right api forti version
    token: String, //The token used fo the api authentification
    url: String, //the base url of the object. base url: https://<forti-ip/name>+port
    endpoint: String, //api endpoint configured for this object before api interaction
    full_url: String, //full url (base url + endpoint api) => full url  to contact the API
    is_ipv6: bool, //If its true, we request the equivalent objects in IPv6 to the API (ex: address => address6)
    api_obj_type: String, //the type of object (addr, addrGroup, policy, ...) => It permit to detect the adapted api endpoint
    api_obj_name: String, //name of the object to request to API. Empty => All objects type defined by "api_obj_name" value will be displayed by the forti APU
    vd: String, //the VDOM to request
}

//Methods of Addr object hertied of the main Trait ApiObj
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

//Specific methods of Addr, not related to the main Trait APiObj
impl Addr{
    //The object constructor
    pub fn new(version: String, token: String, url: String, is_ipv6: bool, api_obj_name: String, vd: String) -> Self {
        Self {
            version: version,
            token: token,
            url: url,
            endpoint: String::new(),
            full_url: String::new(),
            is_ipv6: is_ipv6,
            api_obj_type: String::from("addr"), //Define the type of fortigate object, addr for address fortigate object
            api_obj_name: api_obj_name,
            vd: vd,
        }
    }
}


/*Attributes of AddrGrp object, a derivation of APIObj Trait. It cover needed configuration to read/create/modify fortigate addresses objects via API.
*It cover needed configuration to read/create/modify fortigate addresses group objects via API.
*/
#[allow(dead_code)]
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
    pub fn new(version: String, token: String, url: String, is_ipv6: bool, api_obj_name: String, vd: String) -> Self {
        Self {
            version: version,
            token: token,
            url: url,
            endpoint: String::new(),
            full_url: String::new(),
            is_ipv6: is_ipv6,
            api_obj_type: String::from("addrGrp"),
            api_obj_name: api_obj_name,
            vd: vd,
        }
    }
}
