# forti-api

A crate developed in rust to interact with Fortigate API. This crate was developed in the goal to manipulate easily Fortigate firewall objects by code and automatisation. 
The first vocation of this crate is not to cover the entire API. If some contributors want to expand the coverage supported by this API, they are welcome.

## Features
- Subnet Address object: Read,Write,Modify
- FQDN Address object: Read,Write,Modify
- Mac Address object: Read,Write,Modify
- Ipprefix Address object (equivalent of subnet Address object in IPv6): Read,Write,Modify
- Geography address object: Read
- Dynamic Address object: Read
- Other address objects type are not currently supported

- Address group: Read,Write,Modify

- Service: Read,Write,Modify

- Service Group: Read,Write,Modify

- Following policies settings are supported:
  - id: Read,Write,Modify
  - name: Read,Write,Modify
  - uuid: Read
  - src interface: Read,Write,Modify
  - dst interface: Read,Write,Modify
  - action: Read,Write,Modify
  - src address: Read,Write,Modify
  - src address IPv6: Read,Write,Modify
  - dst address: Read,Write,Modify
  - dst address IPv6: Read,Write,Modify
  - service: Read,Write,Modify
  - schedule: Read,Write,Modify
  - policy-expiry: Read,Write,Modify
  - policy-expiry in UTC: Read,Write,Modify
  - logtraffic: Read,Write,Modify
  - auto_asic_offlad: Read,Write,Modify
  - nat: Read,Write,Modify
  - tcp_mss_receiver: Read,Write,Modify
  - tcp_mss_sender: Read,Write,Modify

- VDOM support:
  - Can choose the VDOM to request

- FortiOS version support:
  - v7.4
  - v7.6 => In testing

- Hashicorp Vault to retrieve the Fortigate API token
  - A secret in KV2 Engine is supported only 

## Installation
This crate is available on crates.io so you can use cargo add command or add the crate in your Cargo.toml: 
```bash
forti-api = "version"
```

## Usage
### General understanding
The forti-api crate use an object type name to match with Fortigate firewall object type:
- addr => address object
- addrGrp => address Group object
- svc => Service object
- svcGrp => Service Group object
- policy => Policy object

When you will create a forti-api object and manipulate it you will need to use these object type name like this:

```rust
//We use "addrGrp" with a uppercase "G" to create a forti-api object that will be able to manipulate an firewall address group object
let mut fw01 = client::Client::new("addrGrp".to_string(), "v7.4".to_string(), "VDOM_WAN".to_string(), "fw01.example.fr".to_string(), 1043);

//Some code...


fw01.init();

//To manipulate attributes of the object we use "addrgrp" with a lowercase "g" => Its works in the same manner for a Service Group object
let address_to_read = fw01.addrgrp.get_name();
```

You need to init the api-object always before any work on it. You can init like this:

```rust
//Init the object => It request the Fortigate API to collect all existing objects depending of parameters configured the object creation
fw01.init();
```
If you use Hashicorp Vault and you don't want to collect objects by the API during the init you have this method (its supposed you already configured the forti-api object attributes regardings Vault information before the call of this method):

```rust
//Create the object
let mut fw01_modified = client::Client::new("addr".to_string(), "v7.4".to_string(), "VDOM_WAN".to_string(), "fw01.example.fr".to_string(), 20443);

    //The address of your Hashicorp Vault server
    fw01_modified.vault_addr = "https://vault.example.fr".to_string();
    //The name of your KV2 Engine
    fw01_modified.kv2_eng_name = "network".to_string();
    //The name for your secret that contain the Fortigate token
    fw01_modified.vault_secret_name = "fortigate_api_token".to_string();
    //The name of the field "Key" of your secret
    fw01_modified.vault_secret_key = "token_for_forti_api".to_string();
    //The token to give to forti-api lib to retrieve the token in your Hashicorp Vault server
    fw01_modified.vault_token = "vault_token".to_string();

    //Init without Fortigate API request
    fw01_modified.init_vault();
```

### Example: Read all object address
Below an example to read the name of all objects in IPv4
```rust
//Create an forti-api object and we specify the wanted firewall object type to read, addr for address
// We specify also the wanted version + the VDOM to request, the name or IP of firewall and the port
let mut fw01 = client::Client::new("addr".to_string(), "v7.4".to_string(), "VDOM_WAN".to_string(), "fw01.example.fr".to_string(), 1043);

//Define the used token to authenticate on the Fortigate API
fw01.fortigate_api_token= "<apitoken>";

//Init the object => It request the Fortigate API to collect all existing IPv4 objects in the VDOM
fw01.init();

//Once the init method is executed, you are ready to read information about fortigate firewall objects
//Here we display the name of all received address objects
let address_to_read = fw01.addr.get_name();
    for elem in address_to_read {
        println!("elem {:?}", elem);
    }
```
You can read other attribute of address firewall objects like this (display UUID):

```rust
//Here we display the uuid of all received address objects
let address_to_read = fw01.addr.get_uuid();
    for elem in address_to_read {
        println!("elem {:?}", elem);
    }
```

Display the type(kind here because type is a keyword):

```rust
//Here we display the type of all received address objects
let address_to_read = fw01.addr.get_kind();
    for elem in address_to_read {
        println!("elem {:?}", elem);
    }
```
You can display followings attributes:
- name
- uuid
- kind (type)
- subnet
- macaddr
- fqdn
- ...

Each attribute have a getter, it is the way to find all attributes that you can read.

### Example: Read all services
Below an example to read the name of all services in IPv4
```rust
//Create an forti-api object and we specify the wanted firewall object type to read, svc for service
// We specify also the wanted version + the VDOM to request, the name or IP of firewall and the port
let mut fw01 = client::Client::new("svc".to_string(), "v7.4".to_string(), "VDOM_WAN".to_string(), "fw01.example.fr".to_string(), 1043);

//Define the used token to authenticate on the Fortigate API
fw01.fortigate_api_token= "<apitoken>";

//Init the object => It request the Fortigate API to collect all existing IPv4 existing objects in the VDOM
fw01.init();

//Once the init method is executed, you are ready to read information about fortigate firewall objects
//Here we display the name of all received services objects
let address_to_read = fw01.svc.get_name();
    for elem in address_to_read {
        println!("elem {:?}", elem);
    }
```
You can read other attribute of service firewall objects like this (display UUID):

```rust
//Here we display the uuid of all received address objects
let address_to_read = fw01.addr.get_uuid();
    for elem in address_to_read {
        println!("elem {:?}", elem);
    }
```

You can display followings attributes:
- name
- uuid
- tcp-portrange
- udp-portrange
- ...

Each attribute have a getter, it is the way to find all attributes that you can read.

### Read IPv6 Addres object type
Before the init method, you juste need to define the ipv6 mode like this:

```rust
fw01.is_ipv6 = true;
```

### Read a specific object name
Instead of request all object of a same type during the init, you can ask a specific object to the API during the init.
You just need to set the object name attribute like this:
```rust
fw01.obj_name = "wifi_subnet".to_string();
```
In the case of policy, you just need to put the id instead of the name like this:
```rust
fw01.obj_name = "49".to_string();
```

### Read others firewall objects type
Its work like previous examples. You just need to use the right object type name when you create your forti-api object and manipulate it when it needed.

## Create/Modify an object
Here an example of the creation of an object:
```rust
let mut fw01_modified = client::Client::new("svc".to_string(), "v7.4".to_string(), "VDOM_WAN".to_string(), "fw01.int.dcloud.fr".to_string(), 20443);

    

    fw01_modified.init_vault();

    //Vector that contain the name of the service
    let vec_name: Vec<String> = vec!["forti_api_service".to_string()];

    //Vector that contain the name of the category
    //Left empty if you want to create the service as "Uncategorized"
    let vec_category: Vec<String> = vec!["".to_string()];
    //Vector that contain the wanted protocol
    let vec_protocol: Vec<String> = vec!["TCP/UDP/SCTP".to_string()];

    //Vector that contain port or the port range
    // 9000:9500 — 9500 is the source port. To specify a range, use 9000-9500, and of course you can combine both.
    let vec_tcp_range: Vec<String> = vec!["9000-9515:9500-9510".to_string()];
    //Vector that contain the udp port or the port range
    let vec_udp_range: Vec<String> = vec!["0".to_string()];


    //Set the forti-api attributes with created vectors
    fw01_modified.svc.set_name(vec_name);
    fw01_modified.svc.set_category(vec_category);
    fw01_modified.svc.set_protocol(vec_protocol);
    fw01_modified.svc.set_tcp_port_range(vec_tcp_range);
    fw01_modified.svc.set_udp_port_range(vec_udp_range);

    //Give JSON field name to api_send to serialize in JSON
    //We precise the HTTP method "POST" used during the creation of an object
    fw01_modified.api_send(&mut ["name", "category", "protocol", "tcp-portrange", "udp-portrange"], "POST");
```
