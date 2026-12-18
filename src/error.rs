//It is the centralized file for errors. It contains function to handle errors and sanitize data send by the user

use regex::Regex;
use std::net::IpAddr;

pub fn sanitize_obj_type(obj_type: &String){

    if obj_type != "addr" && obj_type != "addrGrp" && obj_type != "svc" && obj_type != "svcGrp" && obj_type != "policy" {
        eprintln!("Error, the given object type name is incorrect !");
        std::process::exit(1);

    }
}

pub fn sanitize_obj_name(obj_name: &String){
    let unwaned_special_chars_re = Regex::new(r#"[=:*?"',;!{}\[\]()'<>|]+"#).unwrap();

    if unwaned_special_chars_re.is_match(obj_name.as_str()) {
        eprintln!("Error ! The given object name '{}' contain invalid special character", obj_name);
        std::process::exit(1);
    }
}

pub fn sanitize_version(version: &String) -> String{
    let unwaned_special_chars_re = Regex::new(r#"[=:*?"',;!{}\[\]()'<>|]+"#).unwrap();

    let mut version_returned = version.clone();

    if unwaned_special_chars_re.is_match(version.as_str()) {
        eprintln!("Error ! The given object name '{}' contain invalid special character", version);
        std::process::exit(1);
    }

    if version == "7.4" && version != "v7.4"{
        version_returned = "v7.4".to_string();
    }
    else if version == "7.6" && version != "v7.6"{
        version_returned = "v7.6".to_string();
    }
    else{
        eprintln!("Error ! the given firmware version do not respect  the format !");
        std::process::exit(1);
    }
    version_returned
}

pub fn vd_sanitize(vd: &String){
    let unwaned_special_chars_re = Regex::new(r#"[=:*?"',;!{}\[\]()'<>|]+"#).unwrap();

    if unwaned_special_chars_re.is_match(vd.as_str()) {
        eprintln!("Error ! The given VDOM name '{}' contain invalid special character", vd);
        std::process::exit(1);
    }
}

pub fn forti_name_sanitize(forti_name: &String){
    let unwaned_special_chars_re = Regex::new(r#"[=:*?"',;!{}\[\]()'<>|]+"#).unwrap();
    let char_re = Regex::new(r#"[a-z]"#).unwrap();

    if unwaned_special_chars_re.is_match(forti_name.as_str()) {
        eprintln!("Error ! The given fortigate name '{}' contain invalid special character", forti_name);
        std::process::exit(1);
    }

    if forti_name.chars().any(|c| c.is_uppercase()){
        eprintln!("Error ! The given fortigate name '{}' contain uppercase !", forti_name);
        std::process::exit(1);
    }

    if forti_name.parse::<IpAddr>().is_err() && !char_re.is_match(forti_name.as_str()){
        eprintln!("Error ! The given fortigate name '{}' is invalid!", forti_name);
        std::process::exit(1);
    }

}

pub fn vault_addr_sanitize(vault_addr: &String){
    let unwaned_special_chars_re = Regex::new(r#"[=*?"',;!{}\[\]()'<>|]+"#).unwrap();
    let char_re = Regex::new(r#"[a-z]"#).unwrap();

    if unwaned_special_chars_re.is_match(vault_addr.as_str()) {
        eprintln!("Error ! The given vault address '{}' contain invalid special character", vault_addr);
        std::process::exit(1);
    }

    if vault_addr.chars().any(|c| c.is_uppercase()){
        eprintln!("Error ! The given vault address '{}' contain uppercase !", vault_addr);
        std::process::exit(1);
    }
}

pub fn kv2_eng_name_sanitize(kv2_eng_name: &String){
    let unwaned_special_chars_re = Regex::new(r#"[=:*?"',;!{}\[\]()'<>|]+"#).unwrap();
    let char_re = Regex::new(r#"[a-z]"#).unwrap();

    if unwaned_special_chars_re.is_match(kv2_eng_name.as_str()) {
        eprintln!("Error ! The given kv2 engine name '{}' contain invalid special character", kv2_eng_name);
        std::process::exit(1);
    }

}

pub fn vault_secret_name_sanitize(vault_secret_name: &String){
    let unwaned_special_chars_re = Regex::new(r#"[=:*?"',;!{}\[\]()'<>|]+"#).unwrap();
    let char_re = Regex::new(r#"[a-z]"#).unwrap();

    if unwaned_special_chars_re.is_match(vault_secret_name.as_str()) {
        eprintln!("Error ! The given vault secret name '{}' contain invalid special character", vault_secret_name);
        std::process::exit(1);
    }
}

pub fn vault_secret_key_sanitize(vault_secret_key: &String){
    let unwaned_special_chars_re = Regex::new(r#"[=:*?"',;!{}\[\]()'<>|]+"#).unwrap();
    let char_re = Regex::new(r#"[a-z]"#).unwrap();

    if unwaned_special_chars_re.is_match(vault_secret_key.as_str()) {
        eprintln!("Error ! The given vault secret Key '{}' contain invalid special character", vault_secret_key);
        std::process::exit(1);
    }
}

pub fn vault_token_sanitize(vault_token: &String){
    let unwaned_special_chars_re = Regex::new(r#"[=:*?"',;!{}\[\]()'<>|]+"#).unwrap();
    let char_re = Regex::new(r#"[a-z]"#).unwrap();

    if unwaned_special_chars_re.is_match(vault_token.as_str()) {
        eprintln!("Error ! The given vault token '{}' contain invalid special character", vault_token);
        std::process::exit(1);
    }
}

pub fn vault_forti_token_sanitize(forti_token_api: &String){
    let unwaned_special_chars_re = Regex::new(r#"[=:*?"',;!{}\[\]()'<>|]+"#).unwrap();
    let char_re = Regex::new(r#"[a-z]"#).unwrap();

    if unwaned_special_chars_re.is_match(forti_token_api.as_str()) {
        eprintln!("Error ! The given vault token '{}' contain invalid special character", forti_token_api);
        std::process::exit(1);
    }
}

pub fn check_token(vault_addr: &String, fortigate_api_token: &String){
    if vault_addr == "undefined" && fortigate_api_token == "undefined"{
        eprintln!("Error ! You need to configure the forti-lib Client object with the fortigate api token or with Hashicorp Vault information to retrieve the fortigate api token");
        std::process::exit(1);
    }
    else if vault_addr != "undefined" && fortigate_api_token != "undefined"{
        eprintln!("Error ! You cannot define Hashicorp Vault information to retrieve fortigate api token and give directly the fortigate token api");
        std::process::exit(1);
    }
}

pub fn check_vault_settings(vault_addr: &String, vault_token: &String, vault_secret_key: &String, vault_secret_name: &String, kv2_eng_name: &String){
    if vault_addr != "undefined"{
        if vault_token.is_empty() || vault_secret_key.is_empty() || vault_secret_name.is_empty() || kv2_eng_name.is_empty() {
            eprintln!("Error ! All data required to contact your Hashicorp Vault are not satisfied");
            std::process::exit(1);
        }

    }
    else{

    }
}
