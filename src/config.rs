pub fn get_token() -> String{
"85rj9c43gd3bs6pgkzjf9xcdshGb9Q".to_string()
}

pub fn build_base_url(forti_ip: String, forti_port: u16) -> String{

    let base_url = "https://".to_string() + forti_ip.as_str() + ":" + forti_port.to_string().as_str();

    base_url

}
