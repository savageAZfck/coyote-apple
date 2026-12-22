#include <stdint.h>
#define CN23XX_INTR_PKT_DATA 0
#define CN23XX_INTR_VF_MBOX 0
#define OCTEON_ALL_INTR 0
#define OCTEON_CN23XX_REV_1_1 0
#define OCTEON_MBOX_INTR 0
#define OCTEON_OUTPUT_INTR 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t oct__intr_mask64;
  int64_t oct__intr_enb_reg64;
  int64_t oct__sriov_info;
  int64_t oct__rev_id;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
  int64_t mmio_in_0;
  int64_t mmio_out_1;
  int64_t mmio_addr_1;
  int64_t mmio_in_1;
  int64_t mmio_out_2;
  int64_t mmio_addr_2;
} St_cn23xx_enable_pf_interrupt;
St_cn23xx_enable_pf_interrupt cn23xx_enable_pf_interrupt(St_cn23xx_enable_pf_interrupt s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_oct__intr_mask64, int64_t in_oct__intr_enb_reg64, int64_t in_oct__sriov_info, int64_t in_oct__rev_id, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t in_mmio_in_0, int64_t in_mmio_out_1, int64_t in_mmio_addr_1, int64_t in_mmio_in_1, int64_t in_mmio_out_2, int64_t in_mmio_addr_2, int64_t intr_flag) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_intr_val_v0_0 = 0;  if (intr_flag == OCTEON_ALL_INTR) { s.mmio_out_0 ^= (((in_oct__intr_mask64)) ^ in_mmio_out_0);  } else { if (intr_flag & OCTEON_OUTPUT_INTR) {int64_t lv_intr_val_v1_1 = (in_mmio_in_0); int64_t lv_intr_val_v2_2 = ((lv_intr_val_v1_1) | (CN23XX_INTR_PKT_DATA));  s.mmio_out_1 ^= (((lv_intr_val_v2_2)) ^ in_mmio_out_1); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq);  } else { if ((intr_flag & OCTEON_MBOX_INTR) &&
		   (in_oct__sriov_info.max_vfs > 0)) { if (in_oct__rev_id >= OCTEON_CN23XX_REV_1_1) {int64_t lv_intr_val_v3_3 = (in_mmio_in_1); int64_t lv_intr_val_v4_4 = ((lv_intr_val_v3_3) | (CN23XX_INTR_VF_MBOX));  s.mmio_out_2 ^= (((lv_intr_val_v4_4)) ^ in_mmio_out_2); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } } else { s.ret ^= (((in_ret)) ^ in_ret); } } }
  return s;
}
