#include "wx_features_check_shim.h"
netdev_features_t wx_features_check(struct sk_buff *skb,
				    struct net_device *netdev,
				    netdev_features_t features)
{
	struct wx *wx = netdev_priv(netdev);

	if (!skb->encapsulation)
		return features;

	if (wx->mac.type == wx_mac_em)
		return features & ~NETIF_F_CSUM_MASK;

	if (unlikely(skb_inner_mac_header(skb) - skb_transport_header(skb) >
		     WX_MAX_TUNNEL_HDR_LEN))
		return features & ~NETIF_F_CSUM_MASK;

	if (skb->inner_protocol_type == ENCAP_TYPE_ETHER &&
	    skb->inner_protocol != htons(ETH_P_IP) &&
	    skb->inner_protocol != htons(ETH_P_IPV6) &&
	    skb->inner_protocol != htons(ETH_P_TEB))
		return features & ~(NETIF_F_CSUM_MASK | NETIF_F_GSO_MASK);

	return features;
}