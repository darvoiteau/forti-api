pub mod v7_4;
pub mod v7_6;

pub trait FortiOSVer {
    fn get_policy_endpoint(&self, id: u32) -> String;
    fn get_addr_endpoint() -> String;
    fn get_addrgrp_endpoint(&self, addrgrp: String) -> String;
    fn get_addr6_endpoint(&self, addr6: String) -> String;
    fn get_addrgrp6_endpoint(&self, addrgrp6: String) -> String;
    fn get_svc_endpoint(&self, svc: String) -> String;
    fn get_svcgrp_endpoint(&self, svcgrp: String) -> String;
}
