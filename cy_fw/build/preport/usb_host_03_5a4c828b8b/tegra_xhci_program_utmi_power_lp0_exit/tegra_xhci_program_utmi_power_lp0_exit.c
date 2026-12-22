#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t tegra__soc__num_types;
  int64_t tegra__soc__phy_types;
  int64_t tegra__num_usb_phys;
  int64_t tegra;
  int64_t tegra__lp0_utmi_pad_mask;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
} St_tegra_xhci_program_utmi_power_lp0_exit;
St_tegra_xhci_program_utmi_power_lp0_exit tegra_xhci_program_utmi_power_lp0_exit(St_tegra_xhci_program_utmi_power_lp0_exit s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_tegra__soc__num_types, int64_t in_tegra__soc__phy_types, int64_t in_tegra__num_usb_phys, int64_t in_tegra, int64_t in_tegra__lp0_utmi_pad_mask, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_i_v0_0 = 0; int64_t lv_index_to_usb2_v0_1 = 0;  ; for(lv_i_v0_0 = 0; lv_i_v0_0 < in_tegra__soc__num_types; lv_i_v0_0++) {
		if(in_ext_ret_0 == 0)
			lv_index_to_usb2_v0_1 = lv_i_v0_0;
	} for(lv_i_v0_0 = 0; lv_i_v0_0 < in_tegra__num_usb_phys; lv_i_v0_0++) {
		if(!in_ext_ret_1)
			continue;

		phy = in_ext_ret_2;
		if(in_tegra__lp0_utmi_pad_mask & (1 << (lv_i_v0_0)))
			s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
		else
			in_ext_ret_3;
	}
  return s;
}
