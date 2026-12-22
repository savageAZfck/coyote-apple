#include <stdint.h>
#define CONFIG_DEBUG_FS 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t chan__client_count;
  int64_t chan;
  int64_t chan__device__privatecnt;
  int64_t chan__device__cap_mask;
  int64_t chan__slave;
  int64_t chan__dev__device;
  int64_t chan__slave__kobj;
  int64_t chan__name;
  int64_t chan__dbg_client_name;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_dma_release_channel;
St_dma_release_channel dma_release_channel(St_dma_release_channel s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_chan__client_count, int64_t in_chan, int64_t in_chan__device__privatecnt, int64_t in_chan__device__cap_mask, int64_t in_chan__slave, int64_t in_chan__dev__device, int64_t in_chan__slave__kobj, int64_t in_chan__name, int64_t in_chan__dbg_client_name, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (--in_chan__device__privatecnt == 0) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } if (in_chan__slave) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.chan__name ^= (((0)) ^ in_chan__name); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.chan__slave ^= (((0)) ^ in_chan__slave); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } #ifdef CONFIG_DEBUG_FS
	in_ext_ret_0; s.chan__dbg_client_name ^= (((0)) ^ in_chan__dbg_client_name); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); #endif
	in_ext_ret_1; 
  return s;
}
