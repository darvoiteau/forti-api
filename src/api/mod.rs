use curl::easy::{Easy, List};

use crate::config;
pub mod firewall;

pub trait ApiObj {

    fn get_url(&self) -> &String;
    fn get_endpoint(&self) -> &String;
    fn set_full_url(&mut self) -> &mut String;
    fn build_full_url(&mut self){
        *self.set_full_url() = self.get_url().to_owned() + self.get_endpoint();
    }
    fn api_request(&mut self){
        let mut api_response = Vec::new();
        let mut api_request = Easy::new();

        api_request.url(self.set_full_url().as_str()).unwrap();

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

        let body = String::from_utf8_lossy(&api_response);

    }

}
