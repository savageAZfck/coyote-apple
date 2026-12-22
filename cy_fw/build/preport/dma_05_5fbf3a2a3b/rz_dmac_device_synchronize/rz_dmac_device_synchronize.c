#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t chan;
  int64_t chan__dev;
  int64_t chan__index;
  int64_t chan__info__default_dma_req_no;
  int64_t ext_ret_0;
} St_rz_dmac_device_synchronize;
St_rz_dmac_device_synchronize rz_dmac_device_synchronize(St_rz_dmac_device_synchronize s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_chan, int64_t in_chan__dev, int64_t in_chan__index, int64_t in_chan__info__default_dma_req_no, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_chstat_v0_0 = 0;  int64_t ret; ret = in_ext_ret_0; if (ret < 0) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
