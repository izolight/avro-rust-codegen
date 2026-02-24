pub mod com {
    pub mod swisscom {
        pub mod thor {
            pub mod cpbroker {
                pub mod common {
                    #[derive(Debug, PartialEq, Eq, Clone, serde::Serialize, serde::Deserialize)]
                    pub enum MaxPrefixAction {
                        DISCARD_EXTRA_PATHS,
                        RESTART,
                        WARNING_ONLY,
                    }
                    #[derive(Debug, PartialEq, Eq, Clone, serde::Serialize, serde::Deserialize)]
                    pub enum QosProfile {
                        NOQOS,
                    }
                }
                pub mod model {
                    pub mod dto {
                        #[derive(Debug, PartialEq, Clone, serde::Serialize, serde::Deserialize)]
                        pub struct ConnectionPointDetails {
                            pub cpId: String,
                            pub cpStack: String,
                            pub cpName: String,
                            pub cpType: crate::avro::com::swisscom::thor::model::CpType,
                            pub srcCommunity: String,
                            pub topology: String,
                            pub numberOfInterfaces: Option<i32>,
                            pub routingMode:
                                com::swisscom::thor::cpbroker::model::entity::Topology::RoutingMode,
                            pub encryption: i32,
                            pub platform: String,
                            pub bandwidthReservation: Option<i32>,
                            pub qosProfile:
                                Option<com::swisscom::thor::cpbroker::common::QosProfile>,
                            pub subnetMask: Option<i32>,
                            pub subnetMaskV6: Option<i32>,
                            pub allowedIpPrefixes: Vec<String>,
                            pub aggregateIpPrefixes: Option<Vec<String>>,
                            pub maxPrefixes: Option<i32>,
                            pub maxPrefixThreshold: Option<i32>,
                            pub maxPrefixAction:
                                Option<com::swisscom::thor::cpbroker::common::MaxPrefixAction>,
                            pub maxPrefixRestartTimer: Option<i32>,
                            pub bfdMultiplier: Option<i32>,
                            pub bfdTimer: Option<i32>,
                            pub vasiInstanceId: Option<i32>,
                            pub maxNatSession: Option<i32>,
                            pub pathSteeringHonoring: Option<bool>,
                            pub disableRedistributionOfLinkNetworks: Option<bool>,
                            pub enableService: bool,
                            pub deviceRdGeneration: bool,
                            pub bgpKeyHash: Option<String>,
                            pub bgpLoopPreventionBypass: Option<bool>,
                            pub bgpMultiHop: Option<i32>,
                            pub bgpMultipath: Option<bool>,
                            pub bgpNeighborIgnoreConnectCheck: Option<bool>,
                            pub providerEdgeLinkProtections: Option<bool>,
                            pub localAsn: Option<String>,
                            pub asOverride: Option<bool>,
                            pub unicastRPF: Option<bool>,
                            pub mtu: Option<i32>,
                            pub xConnectRt: Option<String>,
                            pub scnId: Option<String>,
                            pub scnName: Option<String>,
                            pub contractId: Option<String>,
                            pub contractName: Option<String>,
                            pub description: Option<String>,
                            pub instanceId: String,
                            pub vrfs: Vec<VrfDetails>,
                        }
                        #[derive(Debug, PartialEq, Clone, serde::Serialize, serde::Deserialize)]
                        pub struct InterfaceDetails {
                            pub interfaceName: String,
                            pub interfaceIp: Option<String>,
                            pub interfaceNetwork: Option<String>,
                            pub interfaceIpV6: Option<String>,
                            pub interfaceNetworkV6: Option<String>,
                            pub priority: String,
                            pub vlanName: Option<String>,
                            pub vlanId: Option<i32>,
                            pub outerVlanId: Option<i32>,
                            pub peerIps: Option<Vec<InterfacePeerIpDetails>>,
                        }
                        #[derive(Debug, PartialEq, Clone, serde::Serialize, serde::Deserialize)]
                        pub struct InterfacePeerIpDetails {
                            pub peerIp: String,
                            pub peerAsn: String,
                        }
                        #[derive(Debug, PartialEq, Clone, serde::Serialize, serde::Deserialize)]
                        pub struct StaticRouteDetails {
                            pub nextHopIp: String,
                            pub subnets: Vec<String>,
                            pub bfdMultiplier: Option<i32>,
                            pub bfdTimer: Option<i32>,
                        }
                        #[derive(Debug, PartialEq, Clone, serde::Serialize, serde::Deserialize)]
                        pub struct VrfDetails {
                            pub vrfName: String,
                            pub routerName: String,
                            pub routerModel: String,
                            pub interfaces: UnionArrayOfInterfaceDetails,
                            pub routeDistinguisher: String,
                            pub pathControlCommunity: String,
                            pub pathControlCommunityStandby: Option<String>,
                            pub redundancyId: Option<i32>,
                            pub hsrpIp: Option<String>,
                            pub hsrpIpV6: Option<String>,
                            pub staticRoutes: Option<Vec<StaticRouteDetails>>,
                            pub asPrepend: Option<i32>,
                        }
                        #[derive(Debug, PartialEq, Clone)]
                        #[serde(remote = "Self")]
                        pub enum UnionArrayOfInterfaceDetails {
                            Array(Vec<InterfaceDetails>),
                        }
                        impl From<Vec<InterfaceDetails>> for UnionArrayOfInterfaceDetails {
                            fn from(v: Vec<InterfaceDetails>) -> Self {
                                Self::Array(v)
                            }
                        }
                        impl From<UnionArrayOfInterfaceDetails> for Vec<InterfaceDetails> {
                            fn from(v: UnionArrayOfInterfaceDetails) -> Self {
                                let UnionArrayOfInterfaceDetails::Array(v) = v;
                                v
                            }
                        }
                        impl serde::Serialize for UnionArrayOfInterfaceDetails {
                            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
                            where
                                S: serde::Serializer,
                            {
                                match self {
                                    Self::Array(value) => value.serialize(serializer),
                                }
                            }
                        }
                        impl<'de> serde::Deserialize<'de> for UnionArrayOfInterfaceDetails {
                            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
                            where
                                D: serde::Deserializer<'de>,
                            {
                                struct UnionVisitor;
                                impl<'de> serde::de::Visitor<'de> for UnionVisitor {
                                    type Value = UnionArrayOfInterfaceDetails;
                                    fn expecting(
                                        &self,
                                        formatter: &mut std::fmt::Formatter,
                                    ) -> std::fmt::Result {
                                        formatter::write_str(
                                            format!(
                                                " {}",
                                                stringify!(UnionArrayOfInterfaceDetails)
                                            )
                                            .as_str(),
                                        )
                                    }
                                }
                                deserializer.deserialize_any(UnionVisitor)
                            }
                        }
                    }
                    pub mod entity {
                        pub mod Topology {
                            #[derive(
                                Debug, PartialEq, Eq, Clone, serde::Serialize, serde::Deserialize,
                            )]
                            pub enum RoutingMode {
                                DIRECT,
                                STATIC,
                                BGP,
                                VASI,
                            }
                        }
                    }
                }
            }
            pub mod model {
                #[derive(Debug, PartialEq, Eq, Clone, serde::Serialize, serde::Deserialize)]
                pub enum CpType {
                    ENDPOINT,
                    EXTRANET_HUB,
                    HUB,
                }
            }
        }
    }
}
