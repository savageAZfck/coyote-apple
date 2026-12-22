#include <stdint.h>
#define CN23XX_INTR_DMA0_FORCE 0
#define CN23XX_INTR_DMA1_FORCE 0
#define CN23XX_INTR_ERR 0
#define CN23XX_INTR_PKT_DATA 0
#define CN23XX_INTR_VF_MBOX 0
#define IRQ_HANDLED 0
#define LIO_FLAG_MSIX_ENABLED 0
#define OCT_DEV_INTR_DMA0_FORCE 0
#define OCT_DEV_INTR_DMA1_FORCE 0
#define OCT_DEV_INTR_PKT_DATA 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev__pci_dev__dev;
  int64_t dev;
  int64_t dev__intr_sum_reg64;
  int64_t dev__int_status;
  int64_t dev__octeon_id;
  int64_t dev__msix_on;
  int64_t mmio_in_0;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
} St_cn23xx_interrupt_handler;
St_cn23xx_interrupt_handler cn23xx_interrupt_handler(St_cn23xx_interrupt_handler s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev__pci_dev__dev, int64_t in_dev, int64_t in_dev__intr_sum_reg64, int64_t in_dev__int_status, int64_t in_dev__octeon_id, int64_t in_dev__msix_on, int64_t in_mmio_in_0, int64_t in_mmio_out_0, int64_t in_mmio_addr_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_intr64_v0_0 = 0;  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_intr64_v1_1 = (in_mmio_in_0);  s.dev__int_status ^= (((0)) ^ in_dev__int_status); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (lv_intr64_v1_1 & CN23XX_INTR_ERR) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } if (lv_intr64_v1_1 & CN23XX_INTR_VF_MBOX) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } if (in_dev__msix_on != LIO_FLAG_MSIX_ENABLED) { if (lv_intr64_v1_1 & CN23XX_INTR_PKT_DATA) { s.dev__int_status ^= ((((in_dev__int_status) | (OCT_DEV_INTR_PKT_DATA))) ^ in_dev__int_status);  } else { s.ret ^= (((in_ret)) ^ in_ret); } } else { s.ret ^= (((in_ret)) ^ in_ret); } if (lv_intr64_v1_1 & (CN23XX_INTR_DMA0_FORCE)) { s.dev__int_status ^= ((((in_dev__int_status) | (OCT_DEV_INTR_DMA0_FORCE))) ^ in_dev__int_status);  } else { s.ret ^= (((in_ret)) ^ in_ret); } if (lv_intr64_v1_1 & (CN23XX_INTR_DMA1_FORCE)) { s.dev__int_status ^= ((((in_dev__int_status) | (OCT_DEV_INTR_DMA1_FORCE))) ^ in_dev__int_status);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.mmio_out_0 ^= (((lv_intr64_v1_1)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.ret ^= (((IRQ_HANDLED)) ^ in_ret);
  return s;
}
