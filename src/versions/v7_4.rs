use crate::versions::FortiOSVer;

pub struct v7_4_endpoint{}

impl FortiOSVer for v7_4_endpoint{
    fn get_policy_endpoint(&self, id: u32) -> String{
         format!("/api/v2/cmdb/firewall/policy/{}", id)
    }

    fn get_addr_endpoint() -> String {
        "/api/v2/cmdb/firewall/address".to_string()
    }

    fn get_addrgrp_endpoint(&self, addrgrp: String) -> String {
        format!("/api/v2/cmdb/firewall/addrgrp/{}", addrgrp)
    }

    fn get_addr6_endpoint(&self, addr6: String) -> String {
        format!("/api/v2/cmdb/firewall/address/{}", addr6)
    }

    fn get_addrgrp6_endpoint(&self, addrgrp6: String) -> String {
        format!("/api/v2/cmdb/firewall/addrgrp/{}", addrgrp6)
    }

    fn get_svc_endpoint(&self, svc: String) -> String {
        format!("/api/v2/cmdb/firewall.service/custom/{}", svc)
    }

    fn get_svcgrp_endpoint(&self, svcgrp: String) -> String {
        format!("/api/v2/cmdb/firewall.service/group/{}", svcgrp)
    }


}
