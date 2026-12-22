#include <stdint.h>
#define CHCFG_MEM_COPY 0
#define CHCTRL_SETEN 0
#define CHCTRL_STG 0
#define HEADER_LV 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t channel__sa;
  int64_t channel__src;
  int64_t channel__da;
  int64_t channel__dest;
  int64_t channel__tb;
  int64_t channel__len;
  int64_t channel__chcfg;
  int64_t channel__chitvl;
  int64_t channel__chext;
  int64_t channel__header;
  int64_t channel__vc__chan;
  int64_t channel__index;
  int64_t channel__vc__chan__info__default_dma_req_no;
  int64_t channel__chctrl;
} St_rz_dmac_prepare_desc_for_memcpy;
St_rz_dmac_prepare_desc_for_memcpy rz_dmac_prepare_desc_for_memcpy(St_rz_dmac_prepare_desc_for_memcpy s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_channel__sa, int64_t in_channel__src, int64_t in_channel__da, int64_t in_channel__dest, int64_t in_channel__tb, int64_t in_channel__len, int64_t in_channel__chcfg, int64_t in_channel__chitvl, int64_t in_channel__chext, int64_t in_channel__header, int64_t in_channel__vc__chan, int64_t in_channel__index, int64_t in_channel__vc__chan__info__default_dma_req_no, int64_t in_channel__chctrl) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ; ;int64_t lv_chcfg_v0_0 = CHCFG_MEM_COPY;  s.channel__sa ^= (((in_channel__src)) ^ in_channel__sa); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.channel__da ^= (((in_channel__dest)) ^ in_channel__da); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.channel__tb ^= (((in_channel__len)) ^ in_channel__tb); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.channel__chcfg ^= (((lv_chcfg_v0_0)) ^ in_channel__chcfg); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.channel__chitvl ^= (((0)) ^ in_channel__chitvl); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.channel__chext ^= (((0)) ^ in_channel__chext); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.channel__header ^= (((HEADER_LV)) ^ in_channel__header); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.channel__chcfg ^= (((lv_chcfg_v0_0)) ^ in_channel__chcfg); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.channel__chctrl ^= (((CHCTRL_STG | CHCTRL_SETEN)) ^ in_channel__chctrl); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); 
  return s;
}
