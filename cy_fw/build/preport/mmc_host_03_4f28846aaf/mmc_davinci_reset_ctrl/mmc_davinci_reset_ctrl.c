#include <stdint.h>
#define MMCCTL_CMDRST 0
#define MMCCTL_DATRST 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host__base;
  int64_t mmio_in_0;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
} St_mmc_davinci_reset_ctrl;
St_mmc_davinci_reset_ctrl mmc_davinci_reset_ctrl(St_mmc_davinci_reset_ctrl s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host__base, int64_t in_mmio_in_0, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t val) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_temp_v0_0 = 0; int64_t lv_temp_v1_1 = (in_mmio_in_0);  if (val) {int64_t lv_temp_v2_2 = ((lv_temp_v1_1) | (MMCCTL_CMDRST | MMCCTL_DATRST));   } else {int64_t lv_temp_v3_3 = ((lv_temp_v2_2) & (~(MMCCTL_CMDRST | MMCCTL_DATRST)));   } s.mmio_out_0 ^= (((lv_temp_v3_3)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
