#include <stdint.h>
#define DSA_TAG_PROTO_MTK 0
#define ETH_P_8021AD 0
#define ETH_P_8021Q 0
#define MTK_HDR_XMIT_TAGGED_TPID_8100 0
#define MTK_HDR_XMIT_TAGGED_TPID_88A8 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev;
  int64_t dev__dsa_ptr__tag_ops__proto;
  int64_t skb;
  int64_t skb__data;
  int64_t ehdr__h_proto;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_airoha_get_dsa_tag;
St_airoha_get_dsa_tag airoha_get_dsa_tag(St_airoha_get_dsa_tag s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev, int64_t in_dev__dsa_ptr__tag_ops__proto, int64_t in_skb, int64_t in_skb__data, int64_t in_ehdr__h_proto, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

#if in_ext_ret_0
	struct ethhdr *ehdr;int64_t lv_xmit_tpid_v0_0 = 0; int64_t lv_tag_v0_1 = 0;  if (!in_ext_ret_1) { s.ret ^= (((0)) ^ in_ret); } else { if (in_dev__dsa_ptr__tag_ops__proto != DSA_TAG_PROTO_MTK) { s.ret ^= (((0)) ^ in_ret); } else { if (in_ext_ret_2) { s.ret ^= (((0)) ^ in_ret); } else { ehdr = (struct ethhdr *)in_skb__data;int64_t lv_tag_v1_2 = ((in_ehdr__h_proto)); int64_t lv_xmit_tpid_v1_3 = (lv_tag_v1_2 >> 8);  if (((lv_xmit_tpid_v1_3) == (MTK_HDR_XMIT_TAGGED_TPID_8100))) { s.ehdr__h_proto ^= ((((ETH_P_8021Q))) ^ in_ehdr__h_proto); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);int64_t lv_tag_v2_4 = ((lv_tag_v1_2) & (~(MTK_HDR_XMIT_TAGGED_TPID_8100 << 8)));   } else { if (((lv_xmit_tpid_v1_3) == (MTK_HDR_XMIT_TAGGED_TPID_88A8))) { s.ehdr__h_proto ^= ((((ETH_P_8021AD))) ^ in_ehdr__h_proto); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);int64_t lv_tag_v3_5 = ((lv_tag_v2_4) & (~(MTK_HDR_XMIT_TAGGED_TPID_88A8 << 8)));   } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } } s.ret ^= (((lv_tag_v3_5)) ^ in_ret); } } }
  return s;
}
