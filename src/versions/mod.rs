pub mod v7_4;
pub mod v7_6;

pub trait FortiOSVer {
    fn get_policy_endpoint(&self) -> String;
    fn get_addr_endpoint(&self) -> String;
    fn get_addrgrp_endpoint(&self) -> String;
    fn get_addr6_endpoint(&self) -> String;
    fn get_addrgrp6_endpoint(&self) -> String;
    fn get_svc_endpoint(&self) -> String;
    fn get_svcgrp_endpoint(&self) -> String;
}
