use crate::versions::FortiOSVer;

//The object of Fortigatefirmware 7.6.x. It return api endpoint of 7.6.X firmware version
#[allow(non_camel_case_types)]
pub struct v7_6_endpoint{}

impl FortiOSVer for v7_6_endpoint{
    fn get_policy_endpoint(&self) -> String{
         format!("/api/v2/cmdb/firewall/policy")
    }

    fn get_addr_endpoint(&self) -> String {
        "/api/v2/cmdb/firewall/address".to_string()
    }

    fn get_addrgrp_endpoint(&self) -> String {
        format!("/api/v2/cmdb/firewall/addrgrp")
    }

    fn get_addr6_endpoint(&self) -> String {
        format!("/api/v2/cmdb/firewall/address6")
    }

    fn get_addrgrp6_endpoint(&self) -> String {
        format!("/api/v2/cmdb/firewall/addrgrp6")
    }

    fn get_svc_endpoint(&self) -> String {
        format!("/api/v2/cmdb/firewall.service/custom")
    }

    fn get_svcgrp_endpoint(&self) -> String {
        format!("/api/v2/cmdb/firewall.service/group")
    }


}

impl v7_6_endpoint{
    pub fn new() -> Self{
        Self{

        }
    }
}
