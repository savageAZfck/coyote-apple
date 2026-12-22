#include <stdint.h>
#define CHANNEL_0_7_COMMON_BASE 0
#define CHANNEL_0_7_OFFSET 0
#define CHANNEL_8_15_COMMON_BASE 0
#define CHANNEL_8_15_OFFSET 0
#define EACH_CHANNEL_OFFSET 0
#define EINVAL 0
#define ENOMEM 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t channel__index;
  int64_t channel__mid_rid;
  int64_t channel__ch_base;
  int64_t dmac__base;
  int64_t channel__ch_cmn_base;
  int64_t dmac__dev;
  int64_t channel__lmdesc;
  int64_t channel;
  int64_t channel__vc;
  int64_t dmac__engine;
  int64_t channel__ld_queue;
  int64_t channel__ld_free;
  int64_t channel__ld_active;
  int64_t dmac;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
} St_rz_dmac_chan_probe;
St_rz_dmac_chan_probe rz_dmac_chan_probe(St_rz_dmac_chan_probe s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_channel__index, int64_t in_channel__mid_rid, int64_t in_channel__ch_base, int64_t in_dmac__base, int64_t in_channel__ch_cmn_base, int64_t in_dmac__dev, int64_t in_channel__lmdesc, int64_t in_channel, int64_t in_channel__vc, int64_t in_dmac__engine, int64_t in_channel__ld_queue, int64_t in_channel__ld_free, int64_t in_channel__ld_active, int64_t in_dmac, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t index) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; int64_t pdev_irqname[6]; ; int64_t lv_irq_v0_0, ret; s.channel__index ^= (((index)) ^ in_channel__index); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.channel__mid_rid ^= (((-EINVAL)) ^ in_channel__mid_rid); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (index < 8) { s.channel__ch_base ^= (((in_dmac__base + CHANNEL_0_7_OFFSET +
			EACH_CHANNEL_OFFSET * index)) ^ in_channel__ch_base); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.channel__ch_cmn_base ^= (((in_dmac__base + CHANNEL_0_7_COMMON_BASE)) ^ in_channel__ch_cmn_base); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } else { s.channel__ch_base ^= (((in_dmac__base + CHANNEL_8_15_OFFSET +
			EACH_CHANNEL_OFFSET * (index - 8))) ^ in_channel__ch_base); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.channel__ch_cmn_base ^= (((in_dmac__base + CHANNEL_8_15_COMMON_BASE)) ^ in_channel__ch_cmn_base); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } lmdesc = in_ext_ret_0; if (!lmdesc) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-ENOMEM)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); in_channel__vc.desc_free = rz_dmac_virt_desc_free; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_irq_v1_1 = (in_ext_ret_1);  if (lv_irq_v1_1 < 0) { s.ret ^= (((lv_irq_v1_1)) ^ in_ret); } else { irqname = in_ext_ret_3; if (!irqname) { s.ret ^= (((-ENOMEM)) ^ in_ret); } else { ret = in_ext_ret_4; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((ret)) ^ in_ret); } } }
  return s;
}
