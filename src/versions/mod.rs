/* Mod.rs is a main file of the versions folder. It contain the main trait that versions objects derive
 * FortiOSVer is the name of this main Trait. Objects that derives of this Trait are in this folder (versions)
 * Objects of FortiOSVer are objects directly used to interact with the Fortigate API
 */

pub mod v7_4;
pub mod v7_6;

//The main trait
pub trait FortiOSVer {
    fn get_policy_endpoint(&self) -> String; //Return the policy API endpoint depending of  the version
    fn get_addr_endpoint(&self) -> String; //Return the address FW object endpoint API endpoint depending of  the version
    fn get_addrgrp_endpoint(&self) -> String; //Return the addr group FW object API endpoint depending of  the version
    fn get_addr6_endpoint(&self) -> String; //Return the address FW object endpoint API endpoint depending of  the version
    fn get_addrgrp6_endpoint(&self) -> String; //Return the address in IPv6 FW object endpoint API endpoint depending of  the version
    fn get_svc_endpoint(&self) -> String; //Return the service FW object endpoint API endpoint depending of  the version
    fn get_svcgrp_endpoint(&self) -> String; //Return the service group FW object endpoint API endpoint depending of  the version
}
