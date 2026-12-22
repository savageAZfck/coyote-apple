#include <stdint.h>
#define CHCFG_DS_INVALID 0
#define CHCFG_FILL_DDS_MASK 0
#define CHCFG_FILL_SDS_MASK 0
#define EINVAL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t chan__dst_per_address;
  int64_t config__dst_addr;
  int64_t chan__chcfg;
  int64_t config__dst_addr_width;
  int64_t chan__src_per_address;
  int64_t config__src_addr;
  int64_t config__src_addr_width;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_rz_dmac_config;
St_rz_dmac_config rz_dmac_config(St_rz_dmac_config s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_chan__dst_per_address, int64_t in_config__dst_addr, int64_t in_chan__chcfg, int64_t in_config__dst_addr_width, int64_t in_chan__src_per_address, int64_t in_config__src_addr, int64_t in_config__src_addr_width, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_val_v0_0 = 0;  s.chan__dst_per_address ^= (((in_config__dst_addr)) ^ in_chan__dst_per_address); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.chan__chcfg ^= ((((in_chan__chcfg) & (~CHCFG_FILL_DDS_MASK))) ^ in_chan__chcfg); if (in_chan__dst_per_address) {int64_t lv_val_v1_1 = (in_ext_ret_0);  if (lv_val_v1_1 == CHCFG_DS_INVALID) { s.ret ^= (((-EINVAL)) ^ in_ret); } else { s.chan__chcfg ^= ((((in_chan__chcfg) | (((lv_val_v1_1) & (CHCFG_FILL_DDS_MASK) )))) ^ in_chan__chcfg); s.chan__src_per_address ^= (((in_config__src_addr)) ^ in_chan__src_per_address); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.chan__chcfg ^= ((((in_chan__chcfg) & (~CHCFG_FILL_SDS_MASK))) ^ in_chan__chcfg); if (in_chan__src_per_address) {int64_t lv_val_v2_2 = (in_ext_ret_1);  if (lv_val_v2_2 == CHCFG_DS_INVALID) { s.ret ^= (((-EINVAL)) ^ in_ret); } else { s.chan__chcfg ^= ((((in_chan__chcfg) | (((lv_val_v2_2) & (CHCFG_FILL_SDS_MASK) )))) ^ in_chan__chcfg); s.ret ^= (((0)) ^ in_ret); } } else { s.ret ^= (((0)) ^ in_ret); } } } else { s.chan__src_per_address ^= (((in_config__src_addr)) ^ in_chan__src_per_address); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.chan__chcfg ^= ((((in_chan__chcfg) & (~CHCFG_FILL_SDS_MASK))) ^ in_chan__chcfg); if (in_chan__src_per_address) {int64_t lv_val_v3_3 = (in_ext_ret_1);  if (lv_val_v3_3 == CHCFG_DS_INVALID) { s.ret ^= (((-EINVAL)) ^ in_ret); } else { s.chan__chcfg ^= ((((in_chan__chcfg) | (((lv_val_v3_3) & (CHCFG_FILL_SDS_MASK) )))) ^ in_chan__chcfg); s.ret ^= (((0)) ^ in_ret); } } else { s.ret ^= (((0)) ^ in_ret); } }
  return s;
}
