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
let mut fw01_modified = client::Client::new("svc".to_string(), "v7.4".to_string(), "VDOM_WAN".to_string(), "fw01.example.fr".to_string(), 1443);

    fw01_modified.fortigate_api_token= "<apitoken>";

    fw01_modified.init();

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

Here the equivalent if we modify this service. To modify an existing firewall object, you need to precise the object name with "obj_name" attribute and use "PUT" HTTP method instead of "POST":
```rust
let mut fw01_modified = client::Client::new("svc".to_string(), "v7.4".to_string(), "VDOM_WAN".to_string(), "fw01.example.fr".to_string(), 1443);

    fw01_modified.fortigate_api_token= "<apitoken>";

    //Set this attribute, permit to contact the fortigate api on the endpoint of the given object name
    fw01_modified.obj_name = "forti_api_service".to_string();

    fw01_modified.init();

    //Vector that contain the name of the service
    let vec_name: Vec<String> = vec!["forti_api_service".to_string()];

    //Vector that contain the name of the category
    //Left empty if you want to create the service as "Uncategorized"
    let vec_category: Vec<String> = vec!["".to_string()];
    //Vector that contain the wanted protocol
    let vec_protocol: Vec<String> = vec!["TCP/UDP/SCTP".to_string()];

    //Vector that contain port or the port range
    //The defined port will be replaced by 1500
    let vec_tcp_range: Vec<String> = vec!["1500".to_string()];
    //Vector that contain the udp port or the port range
    let vec_udp_range: Vec<String> = vec!["0".to_string()];


    //Set the forti-api attributes with created vectors
    fw01_modified.svc.set_name(vec_name);
    fw01_modified.svc.set_category(vec_category);
    fw01_modified.svc.set_protocol(vec_protocol);
    fw01_modified.svc.set_tcp_port_range(vec_tcp_range);
    fw01_modified.svc.set_udp_port_range(vec_udp_range);

    //Give JSON field name to api_send to serialize in JSON
    //Instead of "POST" we use "PUT" HTTP method => Used when you modify an existing firewall object
    fw01_modified.api_send(&mut ["name", "category", "protocol", "tcp-portrange", "udp-portrange"], "PUT");
```
## Others example

The examples below show how to use `forti-api` to read, create and modify the different Fortigate objects:

| Object type | `Client::new` first argument | Model field on the client |
|---|---|---|
| Address | `"addr"` | `client.addr` |
| Address group | `"addrGrp"` | `client.addrgrp` |
| Service | `"svc"` | `client.svc` |
| Service group | `"svcGrp"` | `client.svcgrp` |
| Firewall policy | `"policy"` | `client.policy` |

All the examples get the Fortigate API token from a **HashiCorp Vault KV2 engine**, so no token is ever written in the code.

### Common setup

Every example needs the same Vault settings, so they are grouped in one small helper function. The examples call it right after `Client::new`.

```rust
use forti_api::client;

/// Fills in the settings used to retrieve the Fortigate API token from Vault.
fn configure_vault(client: &mut client::Client) {
    client.vault_addr = "https://vault.example.com".to_string();  // URL of the Vault server
    client.kv2_eng_name = "network".to_string();                  // name of the KV2 engine
    client.vault_secret_name = "fortigate_api_token".to_string(); // name of the secret in the engine
    client.vault_secret_key = "token".to_string();                // key holding the API token in the secret
    client.vault_token = std::env::var("VAULT_TOKEN")             // your Vault token, read from the environment
        .expect("the VAULT_TOKEN environment variable is not set");
}
```

Arguments of `Client::new`, in order:

```rust
client::Client::new(
    "addr".to_string(),               // object type (see the table above)
    "v7.4".to_string(),               // Fortigate API version
    "VDOM_WAN".to_string(),           // VDOM to work in
    "fw01.example.com".to_string(),   // Fortigate IP or name
    20443,                            // Fortigate HTTPS port
);
```

### How `api_send` works

```rust
client.api_send(&mut ["name", "kind", "macaddr"], "PUT");
```

- The api_send return a String that contain the reply of the Fortigate API.

- The first argument is the list of **fields to send** to the Fortigate. Each name must match a setter you called before (`set_name`, `set_kind`, `set_mac`...).
- The second argument is the **HTTP method**:

| Method | Use | `obj_name` needed? |
|---|---|---|
| `POST` | Create a new object. | No, the name comes from the data you set. |
| `PUT` | Modify an existing object. | Yes, it designates the object to modify. |

- With `PUT`, the value you send replaces the existing one. For example, a member list is replaced by the list you send: to remove a member, send the list again without it.
- `DELETE` removes the whole object. Be careful: it is not a way to remove one value from an object, use `PUT` for that.
- The setters take vectors, and the values at the same position belong to the same object.

### Read the existing objects

`init()` retrieves the token from Vault and loads the existing objects of the chosen type into the client. Here we list the MAC addresses of all the address objects of the VDOM.

```rust
use forti_api::client;

fn main() {
    let mut fw01 = client::Client::new(
        "addr".to_string(),
        "v7.4".to_string(),
        "VDOM_WAN".to_string(),
        "fw01.example.com".to_string(),
        20443,
    );
    configure_vault(&mut fw01);

    // Get the token from Vault and read the address objects from the Fortigate
    fw01.init();

    // Print the MAC address of each object
    let mac_addresses = fw01.addr.get_mac();
    for mac in mac_addresses {
        println!("MAC address: {:?}", mac);
    }
}
```

### Modify an address (MAC address)

Change the MAC address of the existing object `forti_api_mac`.

```rust
use forti_api::client;

fn main() {
    let mut fw01 = client::Client::new(
        "addr".to_string(),
        "v7.4".to_string(),
        "VDOM_WAN".to_string(),
        "fw01.example.com".to_string(),
        20443,
    );
    configure_vault(&mut fw01);
    fw01.init();

    // Values of the object
    let vec_name: Vec<String> = vec!["forti_api_mac".to_string()];
    let vec_kind: Vec<String> = vec!["mac".to_string()];
    let vec_mac: Vec<String> = vec!["D4:DA:1B:CA:5E:B4".to_string()];

    fw01.addr.set_name(vec_name);
    fw01.addr.set_kind(vec_kind);
    fw01.addr.set_mac(vec_mac);

    // Object to modify, then send the change with PUT
    fw01.obj_name = "forti_api_mac".to_string();
    fw01.api_send(&mut ["name", "kind", "macaddr"], "PUT");
}
```

### Create an address group

Create the group `forti_api_grp` with two existing addresses as members. The members must already exist on the Fortigate.

```rust
use forti_api::client;

fn main() {
    let mut fw01 = client::Client::new(
        "addrGrp".to_string(),
        "v7.4".to_string(),
        "VDOM_WAN".to_string(),
        "fw01.example.com".to_string(),
        20443,
    );
    configure_vault(&mut fw01);

    // Only the token is needed to create an object, there is nothing to read first
    fw01.init_vault();

    let vec_name: Vec<String> = vec!["forti_api_grp".to_string()];
    // One list of members per object: here a single group with two members
    let vec_member: Vec<Vec<String>> = vec![vec![
        "forti_api".to_string(),
        "forti_api2".to_string(),
    ]];

    fw01.addrgrp.set_name(vec_name);
    fw01.addrgrp.set_member(vec_member);

    // POST creates the group
    fw01.api_send(&mut ["name", "member"], "POST");
}
```

To change the members of an existing group, use `PUT` and set `fw01.obj_name = "forti_api_grp".to_string();`. Send the complete list of members you want to keep.

### Modify a service

Modify the TCP port ranges of the existing service `forti_api_port_tcp`.

```rust
use forti_api::client;

fn main() {
    let mut fw01 = client::Client::new(
        "svc".to_string(),
        "v7.4".to_string(),
        "VDOM_WAN".to_string(),
        "fw01.example.com".to_string(),
        20443,
    );
    configure_vault(&mut fw01);
    fw01.init_vault();

    // Service to modify
    fw01.obj_name = "forti_api_port_tcp".to_string();

    let vec_name: Vec<String> = vec!["forti_api_port_tcp".to_string()];

    // The category must already exist on the Fortigate, otherwise the API refuses the request.
    // Use an empty string for "Uncategorized" (the value "Uncategorized" itself does not work).
    let vec_category: Vec<String> = vec!["".to_string()];
    let vec_protocol: Vec<String> = vec!["TCP/UDP/SCTP".to_string()];

    // Format: "<destination ports>:<source ports>".
    // A range is written with a dash: "9000-9515" is a range of destination ports,
    // and "9500-9510" a range of source ports. Both can be combined.
    let vec_tcp_range: Vec<String> = vec!["9000-9515:9500-9510".to_string()];
    let vec_udp_range: Vec<String> = vec!["0".to_string()]; // 0 = no UDP port

    fw01.svc.set_name(vec_name);
    fw01.svc.set_category(vec_category);
    fw01.svc.set_protocol(vec_protocol);
    fw01.svc.set_tcp_port_range(vec_tcp_range);
    fw01.svc.set_udp_port_range(vec_udp_range);

    fw01.api_send(
        &mut ["name", "category", "protocol", "tcp-portrange", "udp-portrange"],
        "PUT",
    );
}
```

### Create a service group

Create the group `forti_api_grp_svc` from two existing services.

```rust
use forti_api::client;

fn main() {
    let mut fw01 = client::Client::new(
        "svcGrp".to_string(),
        "v7.4".to_string(),
        "VDOM_WAN".to_string(),
        "fw01.example.com".to_string(),
        20443,
    );
    configure_vault(&mut fw01);
    fw01.init_vault();

    let vec_name: Vec<String> = vec!["forti_api_grp_svc".to_string()];
    // The services must already exist on the Fortigate
    let vec_member: Vec<Vec<String>> = vec![vec![
        "forti_api_port_tcp".to_string(),
        "forti_api_tcp2".to_string(),
    ]];

    fw01.svcgrp.set_name(vec_name);
    fw01.svcgrp.set_member(vec_member);

    fw01.api_send(&mut ["name", "member"], "POST");
}
```

### Modify a firewall policy

Modify the policy with the ID `97`. The interfaces, addresses and services used by the policy must already exist on the Fortigate.

```rust
use forti_api::client;

fn main() {
    let mut fw01 = client::Client::new(
        "policy".to_string(),
        "v7.4".to_string(),
        "VDOM_WAN".to_string(),
        "fw01.example.com".to_string(),
        20443,
    );
    configure_vault(&mut fw01);
    fw01.init_vault();

    // For a policy, the object name is the policy ID
    fw01.obj_name = "97".to_string();

    let vec_name: Vec<String> = vec!["forti_rule_api".to_string()];
    let vec_src_itf: Vec<Vec<String>> = vec![vec!["lan-wan1".to_string()]];
    let vec_dst_itf: Vec<Vec<String>> = vec![vec!["wan_test".to_string()]];
    let vec_action: Vec<String> = vec!["deny".to_string()];
    let vec_src_addr: Vec<Vec<String>> = vec![vec!["forti_api2".to_string()]];
    let vec_dst_addr: Vec<Vec<String>> = vec![vec![
        "forti_api".to_string(),
        "forti_api2".to_string(),
    ]];
    let vec_dst_service: Vec<Vec<String>> = vec![vec![
        "forti_api_port_tcp".to_string(),
        "forti_api_tcp2".to_string(),
    ]];
    let vec_schedule: Vec<String> = vec!["always".to_string()];
    let vec_policy_expiry: Vec<String> = vec!["disable".to_string()];
    let vec_offload: Vec<String> = vec!["enable".to_string()];
    let vec_logtraffic: Vec<String> = vec!["all".to_string()];
    let vec_nat: Vec<String> = vec!["disable".to_string()];
    let vec_tcp_mss_receiver: Vec<u16> = vec![0]; // 0 = default value
    let vec_tcp_mss_sender: Vec<u16> = vec![0];   // 0 = default value

    fw01.policy.set_name(vec_name);
    fw01.policy.set_src_itf(vec_src_itf);
    fw01.policy.set_dst_itf(vec_dst_itf);
    fw01.policy.set_action(vec_action);
    fw01.policy.set_src_addr(vec_src_addr);
    fw01.policy.set_dst_addr(vec_dst_addr);
    fw01.policy.set_dst_service(vec_dst_service);
    fw01.policy.set_schedule(vec_schedule);
    fw01.policy.set_policy_expiry(vec_policy_expiry);
    fw01.policy.set_auto_asic_offload(vec_offload);
    fw01.policy.set_logtraffic(vec_logtraffic);
    fw01.policy.set_nat(vec_nat);
    fw01.policy.set_tcp_mss_receiver(vec_tcp_mss_receiver);
    fw01.policy.set_tcp_mss_sender(vec_tcp_mss_sender);

    // The names are the Fortigate API field names, one per setter used above
    fw01.api_send(
        &mut [
            "name", "srcintf", "dstintf", "action", "srcaddr", "dstaddr", "service",
            "schedule", "policy-expiry", "auto-asic-offload", "logtraffic", "nat",
            "tcp-mss-receiver", "tcp-mss-sender",
        ],
        "PUT",
    );
}
```

### Create an IPv6 address

Create an IPv6 address object. In this example the Fortigate itself is also reached through its IPv6 address, but the two settings are independent: the Fortigate can be reached in IPv4 while managing IPv6 objects.

```rust
use forti_api::client;

fn main() {
    let mut fw01 = client::Client::new(
        "addr".to_string(),
        "v7.4".to_string(),
        "VDOM_WAN".to_string(),
        "2001:db8::1".to_string(), // Fortigate reached through its IPv6 address
        20443,
    );
    configure_vault(&mut fw01);
    fw01.init_vault();

    let vec_name: Vec<String> = vec!["forti_api_v6".to_string()];
    let vec_kind: Vec<String> = vec!["ipprefix".to_string()];
    let vec_ip6: Vec<String> = vec!["2001:db8:1::265/128".to_string()];

    fw01.addr.set_name(vec_name);
    fw01.addr.set_kind(vec_kind);
    fw01.addr.set_ip6(vec_ip6);

    // Work on the IPv6 version of the address objects
    fw01.is_ipv6 = true;

    fw01.api_send(&mut ["name", "kind", "ip6"], "POST");
}
```
