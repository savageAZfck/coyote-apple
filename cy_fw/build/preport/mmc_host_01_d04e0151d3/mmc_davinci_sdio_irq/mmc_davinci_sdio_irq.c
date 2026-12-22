#include <stdint.h>
#define IRQ_HANDLED 0
#define SDIOIST_IOINT 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev_id__base;
  int64_t dev_id__mmc;
  int64_t mmio_in_0;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
} St_mmc_davinci_sdio_irq;
St_mmc_davinci_sdio_irq mmc_davinci_sdio_irq(St_mmc_davinci_sdio_irq s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev_id__base, int64_t in_dev_id__mmc, int64_t in_mmio_in_0, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t irq) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_status_v0_0 = 0; int64_t lv_status_v1_1 = (in_mmio_in_0);  if (lv_status_v1_1 & SDIOIST_IOINT) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.mmio_out_0 ^= (((lv_status_v1_1 | SDIOIST_IOINT)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((IRQ_HANDLED)) ^ in_ret);
  return s;
}
