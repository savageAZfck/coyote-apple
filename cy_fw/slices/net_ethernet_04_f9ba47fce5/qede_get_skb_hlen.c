#include "qede_get_skb_hlen_shim.h"
static u16 qede_get_skb_hlen(struct sk_buff *skb, bool is_encap_pkt)
{
	if (is_encap_pkt)
		return skb_inner_tcp_all_headers(skb);

	return skb_tcp_all_headers(skb);
}