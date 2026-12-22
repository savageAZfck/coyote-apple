#include <stdint.h>
#define CONFIG_ASYNC_TX_ENABLE_CHANNEL_SWITCH 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t tx__chan;
  int64_t chan;
  int64_t tx__lock;
  int64_t ext_ret_0;
} St_dma_async_tx_descriptor_init;
St_dma_async_tx_descriptor_init dma_async_tx_descriptor_init(St_dma_async_tx_descriptor_init s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_tx__chan, int64_t in_chan, int64_t in_tx__lock, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.tx__chan ^= (((in_chan)) ^ in_tx__chan); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); #ifdef CONFIG_ASYNC_TX_ENABLE_CHANNEL_SWITCH
	in_ext_ret_0; #endif 
  return s;
}
