#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t chan__client_count;
  int64_t chan__cap_mask;
  int64_t chan__privatecnt;
  int64_t chan;
  int64_t chan__device__dev;
  int64_t ext_ret_0;
} St_*dma_get_slave_channel;
St_*dma_get_slave_channel *dma_get_slave_channel(St_*dma_get_slave_channel s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_chan__client_count, int64_t in_chan__cap_mask, int64_t in_chan__privatecnt, int64_t in_chan, int64_t in_chan__device__dev, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (in_chan__client_count == 0) { ;int64_t lv_err_v0_0 = 0;  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); in_chan__privatecnt++;int64_t lv_err_v1_1 = (in_ext_ret_0);  if (lv_err_v1_1) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.chan ^= (((0)) ^ in_chan); if (--in_chan__privatecnt == 0) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } } else { s.ret ^= (((in_ret)) ^ in_ret); } } else { s.chan ^= (((0)) ^ in_chan);  } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((in_chan)) ^ in_ret);
  return s;
}
