#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t mmc;
  int64_t vub300__interface;
  int64_t vub300__kref;
  int64_t vub300__irq_mutex;
  int64_t vub300__irqs_queued;
  int64_t vub300__mmc;
  int64_t vub300__irq_disabled;
  int64_t vub300__irq_enabled;
  int64_t ext_ret_0;
} St_vub300_enable_sdio_irq;
St_vub300_enable_sdio_irq vub300_enable_sdio_irq(St_vub300_enable_sdio_irq s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_mmc, int64_t in_vub300__interface, int64_t in_vub300__kref, int64_t in_vub300__irq_mutex, int64_t in_vub300__irqs_queued, int64_t in_vub300__mmc, int64_t in_vub300__irq_disabled, int64_t in_vub300__irq_enabled, int64_t in_ext_ret_0, int64_t enable) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

struct vub300_mmc_host *vub300 = in_ext_ret_0; if (!in_vub300__interface) { s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (enable) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (in_vub300__irqs_queued) { s.vub300__irqs_queued ^= ((((in_vub300__irqs_queued) - (1))) ^ in_vub300__irqs_queued); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { if (in_vub300__irq_disabled) { s.vub300__irq_disabled ^= (((0)) ^ in_vub300__irq_disabled); s.vub300__irq_enabled ^= (((1)) ^ in_vub300__irq_enabled); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { if (in_vub300__irq_enabled) { s.ret ^= (((in_ret)) ^ in_ret); } else { s.vub300__irq_enabled ^= (((1)) ^ in_vub300__irq_enabled); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } } } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.vub300__irq_enabled ^= (((0)) ^ in_vub300__irq_enabled); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  }
  return s;
}
