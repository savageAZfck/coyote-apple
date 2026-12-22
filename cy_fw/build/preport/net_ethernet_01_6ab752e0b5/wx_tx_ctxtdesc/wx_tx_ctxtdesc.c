#include <stdint.h>
#define WX_TXD_DTYP_CTXT 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t tx_ring__next_to_use;
  int64_t tx_ring;
  int64_t tx_ring__count;
  int64_t context_desc__vlan_macip_lens;
  int64_t context_desc__seqnum_seed;
  int64_t context_desc__type_tucmd_mlhl;
  int64_t context_desc__mss_l4len_idx;
  int64_t ext_ret_0;
} St_wx_tx_ctxtdesc;
St_wx_tx_ctxtdesc wx_tx_ctxtdesc(St_wx_tx_ctxtdesc s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_tx_ring__next_to_use, int64_t in_tx_ring, int64_t in_tx_ring__count, int64_t in_context_desc__vlan_macip_lens, int64_t in_context_desc__seqnum_seed, int64_t in_context_desc__type_tucmd_mlhl, int64_t in_context_desc__mss_l4len_idx, int64_t in_ext_ret_0, int64_t vlan_macip_lens, int64_t fcoe_sof_eof, int64_t type_tucmd, int64_t mss_l4len_idx) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_i_v0_0 = in_tx_ring__next_to_use;  context_desc = in_ext_ret_0; lv_i_v0_0++; s.tx_ring__next_to_use ^= ((((lv_i_v0_0 < in_tx_ring__count) ? lv_i_v0_0 : 0)) ^ in_tx_ring__next_to_use); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); type_tucmd |= WX_TXD_DTYP_CTXT; s.context_desc__vlan_macip_lens ^= ((((vlan_macip_lens))) ^ in_context_desc__vlan_macip_lens); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.context_desc__seqnum_seed ^= ((((fcoe_sof_eof))) ^ in_context_desc__seqnum_seed); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.context_desc__type_tucmd_mlhl ^= ((((type_tucmd))) ^ in_context_desc__type_tucmd_mlhl); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.context_desc__mss_l4len_idx ^= ((((mss_l4len_idx))) ^ in_context_desc__mss_l4len_idx); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); 
  return s;
}
