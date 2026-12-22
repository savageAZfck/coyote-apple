#include <stdint.h>
#define MMCCLK_CLKEN 0
#define MMCCLK_CLKRT_MASK 0
#define MMCSD_INIT_CLOCK 0
#define MMC_BUSMODE_OPENDRAIN 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ios__bus_mode;
  int64_t mmc__base;
  int64_t mmc__ns_in_one_cycle;
  int64_t mmc;
  int64_t ios__clock;
  int64_t mmio_in_0;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
  int64_t ext_ret_0;
  int64_t mmio_in_1;
  int64_t mmio_out_1;
  int64_t mmio_addr_1;
  int64_t mmio_in_2;
  int64_t mmio_out_2;
  int64_t mmio_addr_2;
  int64_t mmio_out_3;
  int64_t mmio_addr_3;
} St_calculate_clk_divider;
St_calculate_clk_divider calculate_clk_divider(St_calculate_clk_divider s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ios__bus_mode, int64_t in_mmc__base, int64_t in_mmc__ns_in_one_cycle, int64_t in_mmc, int64_t in_ios__clock, int64_t in_mmio_in_0, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t in_ext_ret_0, int64_t in_mmio_in_1, int64_t in_mmio_out_1, int64_t in_mmio_addr_1, int64_t in_mmio_in_2, int64_t in_mmio_out_2, int64_t in_mmio_addr_2, int64_t in_mmio_out_3, int64_t in_mmio_addr_3) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_open_drain_freq_v0_0 = 0; int64_t lv_mmc_pclk_v0_1 = 0; int64_t lv_mmc_push_pull_freq_v0_2 = 0;  ; if (in_ios__bus_mode == MMC_BUSMODE_OPENDRAIN) {int64_t lv_temp_v0_3 = 0; int64_t lv_open_drain_freq_v1_4 = (((int64_t)lv_mmc_pclk_v0_1
				/ (2 * MMCSD_INIT_CLOCK)) - 1);  if (lv_open_drain_freq_v1_4 > 0xFF) {int64_t lv_open_drain_freq_v2_5 = (0xFF);   } else { s.ret ^= (((in_ret)) ^ in_ret); }int64_t lv_temp_v1_6 = (in_mmio_in_0 & ~MMCCLK_CLKRT_MASK); int64_t lv_temp_v2_7 = ((lv_temp_v1_6) | (lv_open_drain_freq_v2_5));  s.mmio_out_0 ^= (((lv_temp_v2_7)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.mmc__ns_in_one_cycle ^= ((((1000000) / (MMCSD_INIT_CLOCK/1000))) ^ in_mmc__ns_in_one_cycle); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } else {int64_t lv_temp_v3_8 = 0; int64_t lv_mmc_push_pull_freq_v1_9 = (in_ext_ret_0);  if (lv_mmc_push_pull_freq_v1_9 > 0xFF) {int64_t lv_mmc_push_pull_freq_v2_10 = (0xFF);   } else { s.ret ^= (((in_ret)) ^ in_ret); }int64_t lv_temp_v4_11 = (in_mmio_in_1 & ~MMCCLK_CLKEN);  s.mmio_out_1 ^= (((lv_temp_v4_11)) ^ in_mmio_out_1); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_temp_v5_12 = (in_mmio_in_2 & ~MMCCLK_CLKRT_MASK); int64_t lv_temp_v6_13 = ((lv_temp_v5_12) | (lv_mmc_push_pull_freq_v2_10));  s.mmio_out_2 ^= (((lv_temp_v6_13)) ^ in_mmio_out_2); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.mmio_out_3 ^= (((lv_temp_v6_13 | MMCCLK_CLKEN)) ^ in_mmio_out_3); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  }
  return s;
}
