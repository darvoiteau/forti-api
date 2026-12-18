/*config.rs is a file that contain function to configure needed parameters to contact the API like
 * the token, the base url
 */

use vaultrs::kv2;
use vaultrs::client::{VaultClient, VaultClientSettingsBuilder};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;


pub fn build_base_url(forti_name: String, forti_port: u16) -> String{
    let mut base_url = String::new();

    if forti_port != 0 || forti_port != 443 {
        base_url = "https://".to_string() + forti_name.as_str() + ":" + forti_port.to_string().as_str();
    }
    else{
        base_url = "https://".to_string() + forti_name.as_str();
    }

    base_url

}


pub fn get_secret_via_vault(vault_token: &String, vault_addr: &String, kv2_engine_name: &String, secret_name: &String, secret_key: &String) -> String{
    let runtime = tokio::runtime::Runtime::new().unwrap();

    // Create a client of vaultrs crate to request Vault later
    runtime.block_on(async {
        let get_secret = VaultClient::new(
            VaultClientSettingsBuilder::default()
                .address(vault_addr)
                .token(vault_token)
                .build()
                .unwrap()
        ).unwrap();


        /*Call the read method of kv2 of vaultrs crate with necessary info (vault addr, token, wanted secret path, ...)
         * By default vaultrs crate use a struct with hardcoded fields name used as parameter of read method,
         * read method use these fields to extract the json returned by the Vault API, but if fields name do not match
         * any field in the returned json by Vault API, it fail.
         * We use a Hashmap to avoid hardcoded fields. Also, it permit to use the read method dynamically without know
         * secrets fields.
         * The method read permit to return a secret on Vault with given parameters
         */
        let received_secret: HashMap<String, String> = kv2::read(&get_secret, &kv2_engine_name, &secret_name).await.unwrap();

        //The Hashmap contain all fields in the returned JSON and we extract wanted fields via &secret_key var
        // If the json have a field that match the field name contained in the secret_key var we can collect it
        received_secret.get(secret_key).expect("Secret not exist").clone()
    })
}
