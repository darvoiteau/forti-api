use crate::models::ModelObj;

pub type JsonObject = Vec<(String, serde_json::Value)>;
pub type JsonObjects = Vec<JsonObject>;

/*Attributes of ModelAddr object, a derivation of APIObj Trait.
*ModelAddr is the firewall object of addresse type modelized to be easier to manipulate for the user
* Each attribute except the deserialzed_obj are related to json fields for firewall address object type
* The user can read/modify/create value of theses fields and the lib do the rest to convert it in a JSON
* readable field by the fortigate api
*/
//Permit to clone the object
#[derive(Clone)]
pub struct ModelAddr{
    deserialzed_obj: JsonObjects, //the deserialized obj => a Vec that contain one JSON object by index
    name: Vec<String>, //Name of firewall objects after the modelization process
    uuid: Vec<String>, //uuid of firewall objects after the modelization process
    kind: Vec<String>, //type of firewall address objects after the modelization process (type is a rust keyword)
    subnet: Vec<String>, //the subnet of the address objects if it is an ipmask type after the modelization process
    geography: Vec<String>, //geo value of the address objects if it is an geography type after the modelization process
    dynamic: Vec<String>, //dynamic value of the address objects if it is an dynamic type after the modelization process
    fqdn: Vec<String>, //the fqdn of the address objects if it is an fqdn type after the modelization process
    mac: Vec<String>, //the mac addr of the address objects if it is an mac type after the modelization process
    ip6: Vec<String>, //the ipv6 addr subnet for ipv6 address object
}

//Methods herited of the main trait ModelObj
impl ModelObj for ModelAddr{
    fn get_deserialzed_obj(&self) -> &JsonObjects {
        &self.deserialzed_obj
    }

    fn set_desezialzed_obj(&mut self) -> &mut JsonObjects {
        &mut self.deserialzed_obj
    }

    fn set_model_attribute(&mut self) {
        //Define fields to take in the json fortigate api respnse in param of read_fields method
        let fields = &self.read_fields(&["name", "uuid", "type", "subnet", "q_origin_key", "dynamic", "fqdn", "macaddr", "ip6"],&self.deserialzed_obj,);

                //Push in the object attributes data extracted from the JSON depending of given fields
                for elem in fields {
                    self.name.push(
                        elem[0].as_str().unwrap_or("").to_string()
                    );

                    self.uuid.push(
                        elem[1].as_str().unwrap_or("").to_string()
                    );

                    self.kind.push(
                        elem[2].as_str().unwrap_or("").to_string()
                    );

                    /*This if block push in the right object attribute the value depending of the address type
                     * Fortigate have multiple address object type and dependinf of type some fields not exists
                     * For ex: an fqdn address object not have a subnet field in json but it have fqdn field instead
                     */
                    if elem[2] == "ipmask"{
                        self.subnet.push(elem[3].as_str().unwrap_or("").to_string());
                    }
                    else if elem[2] == "geography"{
                        self.geography.push(elem[4].as_str().unwrap_or("").to_string());
                    }
                    else if elem[2] == "dynamic"{
                        self.dynamic.push(elem[5].as_str().unwrap_or("").to_string());
                    }
                    else if elem[2] == "fqdn"{
                        self.fqdn.push(elem[6].as_str().unwrap_or("").to_string());
                    }
                    //Fortigate api return the mac in a sub-field called "macaddr" => it extract mac from subfield
                    // The read_field function return the parent field
                    else if elem[2] == "mac"{
                        let mac = elem[7]
                            .get(0)
                            .and_then(|item| item.get("macaddr"))
                            .and_then(|value| value.as_str())
                            .unwrap_or("");
                        self.mac.push(mac.to_string());
                    }

                    else if elem[2] == "ipprefix"{
                        self.ip6.push(elem[8].as_str().unwrap_or("").to_string());
                    }


                }

    }
}

//Specific methods of the object that not depend of the main trait
impl ModelAddr{

    pub fn get_name(&self) -> &Vec<String>{
        &self.name
    }

    pub fn get_uuid(&self) -> &Vec<String>{
        &self.uuid
    }

    pub fn get_kind(&self) -> &Vec<String>{
        &self.kind
    }

    pub fn get_subnet(&self) -> &Vec<String>{
        &self.subnet
    }

    pub fn get_geography(&self) -> &Vec<String>{
        &self.geography
    }

    pub fn get_dynamic(&self) -> &Vec<String>{
        &self.dynamic
    }

    pub fn get_fqdn(&self) -> &Vec<String>{
        &self.fqdn
    }

    pub fn get_mac(&self) -> &Vec<String>{
        &self.mac
    }

    pub fn get_ip6(&self) -> &Vec<String>{
        &self.ip6
    }

    pub fn set_name(&mut self, name: Vec<String>){
        self.name = name;
    }

    pub fn set_uuid(&mut self, uuid: Vec<String>){
        self.uuid = uuid;
    }

    pub fn set_kind(&mut self, kind: Vec<String>){
        self.kind = kind;
    }

    pub fn set_subnet(&mut self, subnet: Vec<String>){
        self.subnet = subnet;
    }

    pub fn set_geography(&mut self, geography: Vec<String>){
        self.geography = geography;
    }

    pub fn set_dynamic(&mut self, dynamic: Vec<String>){
        self.dynamic = dynamic;
    }

    pub fn set_fqdn(&mut self, fqdn: Vec<String>){
        self.fqdn = fqdn;
    }

    pub fn set_mac(&mut self, mac: Vec<String>){
        self.mac = mac;
    }

    pub fn set_ip6(&mut self, ip6: Vec<String>){
        self.ip6 = ip6;
    }

    //The constructor
    pub fn new() -> Self{
     Self {
         deserialzed_obj: JsonObjects::new(),
         name : Vec::new(),
         uuid: Vec::new(),
         kind: Vec::new(),
         subnet: Vec::new(),
         geography: Vec::new(),
         dynamic: Vec::new(),
         fqdn: Vec::new(),
         mac: Vec::new(),
         ip6: Vec::new(),
     }
    }
}

#[derive(Clone)]
pub struct ModelAddrGrp{
    deserialzed_obj: JsonObjects,
    name: Vec<String>,
    uuid: Vec<String>,
    member: Vec<Vec<String>>, //Member addr Objects contained in this addr group object



}

impl ModelObj for ModelAddrGrp{
    fn get_deserialzed_obj(&self) -> &JsonObjects {
        &self.deserialzed_obj
    }

    fn set_desezialzed_obj(&mut self) -> &mut JsonObjects {
        &mut self.deserialzed_obj
    }

    fn set_model_attribute(&mut self) {
        let fields = &self.read_fields(&["name", "uuid", "member"],&self.deserialzed_obj,);

                for elem in fields {
                    self.name.push(
                        elem[0].as_str().unwrap_or("").to_string()
                    );

                    self.uuid.push(
                        elem[1].as_str().unwrap_or("").to_string()
                    );

                    let members: Vec<String> = elem[2]
                        .as_array()
                        .map(|items| {
                            items.iter()
                                .filter_map(|item| item.get("name")?.as_str())
                                .map(String::from)
                                .collect()
                        })
                        .unwrap_or_default();

                    self.member.push(members);
                }

    }

}

impl ModelAddrGrp{

    pub fn get_name(&self) -> &Vec<String>{
        &self.name
    }

    pub fn get_uuid(&self) -> &Vec<String>{
        &self.uuid
    }

    pub fn get_member(&self) -> &Vec<Vec<String>>{
        &self.member
    }

    pub fn set_name(&mut self, name: Vec<String>){
        self.name = name;
    }

    pub fn set_uuid(&mut self, uuid: Vec<String>){
        self.uuid = uuid;
    }

    pub fn set_member(&mut self, member: Vec<Vec<String>>){
        self.member = member;
    }

    pub fn new() -> Self{
     Self {
         deserialzed_obj: JsonObjects::new(),
         name: Vec::new(),
         uuid: Vec::new(),
         member: Vec::new(),
     }
    }
}
