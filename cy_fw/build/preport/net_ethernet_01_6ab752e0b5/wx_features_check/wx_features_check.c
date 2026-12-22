#include <stdint.h>
#define ENCAP_TYPE_ETHER 0
#define NETIF_F_CSUM_MASK 0
#define NETIF_F_GSO_MASK 0
#define WX_MAX_TUNNEL_HDR_LEN 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t skb__encapsulation;
  int64_t netdev__mac;
  int64_t skb;
  int64_t skb__inner_protocol_type;
  int64_t skb__inner_protocol;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
} St_wx_features_check;
St_wx_features_check wx_features_check(St_wx_features_check s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_skb__encapsulation, int64_t in_netdev__mac, int64_t in_skb, int64_t in_skb__inner_protocol_type, int64_t in_skb__inner_protocol, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t features) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; if (!in_skb__encapsulation) { s.ret ^= (((features)) ^ in_ret); } else { if (in_netdev__mac.type == wx_mac_em) { s.ret ^= (((features & ~NETIF_F_CSUM_MASK)) ^ in_ret); } else { if ((in_ext_ret_0 - in_ext_ret_1 >
		     WX_MAX_TUNNEL_HDR_LEN)) { s.ret ^= (((features & ~NETIF_F_CSUM_MASK)) ^ in_ret); } else { if (in_skb__inner_protocol_type == ENCAP_TYPE_ETHER &&
	    in_skb__inner_protocol != in_ext_ret_2 &&
	    in_skb__inner_protocol != in_ext_ret_3 &&
	    in_skb__inner_protocol != in_ext_ret_4) { s.ret ^= (((features & ~(NETIF_F_CSUM_MASK | NETIF_F_GSO_MASK))) ^ in_ret); } else { s.ret ^= (((features)) ^ in_ret); } } } }
  return s;
}
