#include <stdint.h>
#define BAR0 0
#define BAR1 0
#define ULL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t oct__pci_dev;
  int64_t oct__pci_dev__dev;
  int64_t oct;
  int64_t oct__fn_list;
  int64_t oct__coproc_clock_rate;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
} St_setup_cn23xx_octeon_pf_device;
St_setup_cn23xx_octeon_pf_device setup_cn23xx_octeon_pf_device(St_setup_cn23xx_octeon_pf_device s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_oct__pci_dev, int64_t in_oct__pci_dev__dev, int64_t in_oct, int64_t in_oct__fn_list, int64_t in_oct__coproc_clock_rate, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_data32_v0_0 = 0; int64_t lv_BAR0_v0_1 = 0; int64_t lv_BAR1_v0_2 = 0;  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_BAR0_v1_3 = ((int64_t)(lv_data32_v0_0 & (-1)xf));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_BAR0_v2_4 = ((lv_BAR0_v1_3) | (((int64_t)lv_data32_v0_0 << 32)));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_BAR1_v1_5 = ((int64_t)(lv_data32_v0_0 & (-1)xf));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_BAR1_v2_6 = ((lv_BAR1_v1_5) | (((int64_t)lv_data32_v0_0 << 32)));  if (!lv_BAR0_v2_4 || !lv_BAR1_v2_6) { if (!lv_BAR0_v2_4) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } if (!lv_BAR1_v2_6) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((1)) ^ in_ret); } else { if (in_ext_ret_0) { s.ret ^= (((1)) ^ in_ret); } else { if (in_ext_ret_1) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((1)) ^ in_ret); } else { if (in_ext_ret_2 != 0) { s.ret ^= (((1)) ^ in_ret); } else { if (in_ext_ret_3) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((1)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); in_oct__fn_list.setup_iq_regs = cn23xx_setup_iq_regs; in_oct__fn_list.setup_oq_regs = cn23xx_setup_oq_regs; in_oct__fn_list.setup_mbox = cn23xx_setup_pf_mbox; in_oct__fn_list.free_mbox = cn23xx_free_pf_mbox; in_oct__fn_list.process_interrupt_regs = cn23xx_interrupt_handler; in_oct__fn_list.msix_interrupt_handler = cn23xx_pf_msix_interrupt_handler; in_oct__fn_list.soft_reset = cn23xx_pf_soft_reset; in_oct__fn_list.setup_device_regs = cn23xx_setup_pf_device_regs; in_oct__fn_list.update_iq_read_idx = cn23xx_update_read_index; in_oct__fn_list.bar1_idx_setup = cn23xx_bar1_idx_setup; in_oct__fn_list.bar1_idx_write = cn23xx_bar1_idx_write; in_oct__fn_list.bar1_idx_read = cn23xx_bar1_idx_read; in_oct__fn_list.enable_interrupt = cn23xx_enable_pf_interrupt; in_oct__fn_list.disable_interrupt = cn23xx_disable_pf_interrupt; in_oct__fn_list.enable_io_queues = cn23xx_enable_io_queues; in_oct__fn_list.disable_io_queues = cn23xx_disable_io_queues; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.oct__coproc_clock_rate ^= (((1000000ULL * in_ext_ret_4)) ^ in_oct__coproc_clock_rate); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((0)) ^ in_ret); } } } } }
  return s;
}
