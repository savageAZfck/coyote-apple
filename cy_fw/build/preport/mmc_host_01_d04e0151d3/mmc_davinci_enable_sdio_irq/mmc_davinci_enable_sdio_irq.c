#include <stdint.h>
#define SDIOIEN_IOINTEN 0
#define SDIOIST_IOINT 0
#define SDIOST0_DAT1_HI 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t mmc__base;
  int64_t mmc__mmc;
  int64_t mmc__sdio_int;
  int64_t mmio_in_0;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
  int64_t mmio_in_1;
  int64_t mmio_out_1;
  int64_t mmio_addr_1;
  int64_t mmio_in_2;
  int64_t mmio_out_2;
  int64_t mmio_addr_2;
} St_mmc_davinci_enable_sdio_irq;
St_mmc_davinci_enable_sdio_irq mmc_davinci_enable_sdio_irq(St_mmc_davinci_enable_sdio_irq s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_mmc__base, int64_t in_mmc__mmc, int64_t in_mmc__sdio_int, int64_t in_mmio_in_0, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t in_mmio_in_1, int64_t in_mmio_out_1, int64_t in_mmio_addr_1, int64_t in_mmio_in_2, int64_t in_mmio_out_2, int64_t in_mmio_addr_2, int64_t enable) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; if (enable) { if (!(in_mmio_in_0 & SDIOST0_DAT1_HI)) { s.mmio_out_0 ^= (((SDIOIST_IOINT)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.mmc__sdio_int ^= (((1)) ^ in_mmc__sdio_int); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.mmio_out_1 ^= (((in_mmio_in_1 |
			       SDIOIEN_IOINTEN)) ^ in_mmio_out_1); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq);  } } else { s.mmc__sdio_int ^= (((0)) ^ in_mmc__sdio_int); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.mmio_out_2 ^= (((in_mmio_in_2 & ~SDIOIEN_IOINTEN)) ^ in_mmio_out_2); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq);  }
  return s;
}
