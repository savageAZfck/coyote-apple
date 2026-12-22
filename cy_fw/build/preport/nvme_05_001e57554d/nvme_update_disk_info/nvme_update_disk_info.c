#include <stdint.h>
#define NVME_CTRL_ONCS_DSM 0
#define NVME_DSM_MAX_RANGES 0
#define NVME_NS_FEAT_OPTPERF_MASK 0
#define NVME_NS_FEAT_OPTPERF_MASK_2_1 0
#define NVME_NS_FEAT_OPTPERF_SHIFT 0
#define NVME_QUIRK_DEALLOCATE_ZEROES 0
#define U 0
#define UINT_MAX 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ns__lba_shift;
  int64_t ns;
  int64_t id;
  int64_t lim;
  int64_t id__nsfeat;
  int64_t ns__vs;
  int64_t id__npwg;
  int64_t id__nows;
  int64_t lim__logical_block_size;
  int64_t lim__physical_block_size;
  int64_t lim__io_min;
  int64_t lim__io_opt;
  int64_t ns__quirks;
  int64_t ns__oncs;
  int64_t lim__max_write_zeroes_sectors;
  int64_t ns__max_zeroes_sectors;
  int64_t ns__dmrsl;
  int64_t ns__head;
  int64_t lim__max_hw_discard_sectors;
  int64_t nvm;
  int64_t nvm__npdgl;
  int64_t id__npdg;
  int64_t nvm__npdal;
  int64_t id__npda;
  int64_t lim__discard_granularity;
  int64_t ns__dmrl;
  int64_t lim__max_discard_segments;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
  int64_t ext_ret_5;
  int64_t ext_ret_6;
  int64_t ext_ret_7;
  int64_t ext_ret_8;
  int64_t ext_ret_9;
} St_nvme_update_disk_info;
St_nvme_update_disk_info nvme_update_disk_info(St_nvme_update_disk_info s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ns__lba_shift, int64_t in_ns, int64_t in_id, int64_t in_lim, int64_t in_id__nsfeat, int64_t in_ns__vs, int64_t in_id__npwg, int64_t in_id__nows, int64_t in_lim__logical_block_size, int64_t in_lim__physical_block_size, int64_t in_lim__io_min, int64_t in_lim__io_opt, int64_t in_ns__quirks, int64_t in_ns__oncs, int64_t in_lim__max_write_zeroes_sectors, int64_t in_ns__max_zeroes_sectors, int64_t in_ns__dmrsl, int64_t in_ns__head, int64_t in_lim__max_hw_discard_sectors, int64_t in_nvm, int64_t in_nvm__npdgl, int64_t in_id__npdg, int64_t in_nvm__npdal, int64_t in_id__npda, int64_t in_lim__discard_granularity, int64_t in_ns__dmrl, int64_t in_lim__max_discard_segments, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t in_ext_ret_5, int64_t in_ext_ret_6, int64_t in_ext_ret_7, int64_t in_ext_ret_8, int64_t in_ext_ret_9) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_bs_v0_0 = 1U << in_ns__lba_shift; int64_t lv_atomic_bs_v0_1 = 0; int64_t lv_phys_bs_v0_2 = 0; int64_t lv_io_opt_v0_3 = 0; int64_t lv_npdg_v0_4 = 1; int64_t lv_npda_v0_5 = 1; int64_t lv_valid_v0_6 = 1; int64_t lv_optperf_v0_7 = 0;  if (in_ext_ret_0) {int64_t lv_bs_v1_8 = ((1 << 9)); int64_t lv_valid_v1_9 = (0);   } else { s.ret ^= (((in_ret)) ^ in_ret); }int64_t lv_phys_bs_v1_10 = (lv_bs_v1_8); int64_t lv_atomic_bs_v1_11 = (in_ext_ret_1); int64_t lv_optperf_v1_12 = (in_id__nsfeat >> NVME_NS_FEAT_OPTPERF_SHIFT);  if (in_ns__vs >= in_ext_ret_2) {int64_t lv_optperf_v2_13 = ((lv_optperf_v1_12) & (NVME_NS_FEAT_OPTPERF_MASK_2_1));   } else {int64_t lv_optperf_v3_14 = ((lv_optperf_v2_13) & (NVME_NS_FEAT_OPTPERF_MASK));   } if (lv_optperf_v3_14) {int64_t lv_phys_bs_v2_15 = (lv_bs_v1_8 * (1 + (in_id__npwg)));  if (in_id__nows) {int64_t lv_io_opt_v1_16 = (lv_bs_v1_8 * (1 + (in_id__nows)));   } else { s.ret ^= (((in_ret)) ^ in_ret); } } else { s.ret ^= (((in_ret)) ^ in_ret); } s.lim__logical_block_size ^= (((lv_bs_v1_8)) ^ in_lim__logical_block_size); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.lim__physical_block_size ^= (((in_ext_ret_3)) ^ in_lim__physical_block_size); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.lim__io_min ^= (((lv_phys_bs_v2_15)) ^ in_lim__io_min); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.lim__io_opt ^= (((lv_io_opt_v1_16)) ^ in_lim__io_opt); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if ((in_ns__quirks & NVME_QUIRK_DEALLOCATE_ZEROES) &&
	    (in_ns__oncs & NVME_CTRL_ONCS_DSM)) { s.lim__max_write_zeroes_sectors ^= (((UINT_MAX)) ^ in_lim__max_write_zeroes_sectors);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); else
		s.lim__max_write_zeroes_sectors ^= (((in_ns__max_zeroes_sectors)) ^ in_lim__max_write_zeroes_sectors); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (in_ns__dmrsl && in_ns__dmrsl <= in_ext_ret_4) { s.lim__max_hw_discard_sectors ^= (((in_ext_ret_5)) ^ in_lim__max_hw_discard_sectors);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); else if(in_ns__oncs & NVME_CTRL_ONCS_DSM)
		s.lim__max_hw_discard_sectors ^= (((UINT_MAX)) ^ in_lim__max_hw_discard_sectors); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); else
		s.lim__max_hw_discard_sectors ^= (((0)) ^ in_lim__max_hw_discard_sectors); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (lv_optperf_v3_14 & 0x2 && in_nvm && in_nvm__npdgl) {int64_t lv_npdg_v1_17 = ((in_nvm__npdgl));   } else { if (lv_optperf_v3_14 & 0x1) {int64_t lv_npdg_v2_18 = (in_ext_ret_6);   } else { s.ret ^= (((in_ret)) ^ in_ret); } } if (lv_optperf_v3_14 & 0x2 && in_nvm && in_nvm__npdal) {int64_t lv_npda_v1_19 = ((in_nvm__npdal));   } else { if (lv_optperf_v3_14) {int64_t lv_npda_v2_20 = (in_ext_ret_7);   } else { s.ret ^= (((in_ret)) ^ in_ret); } } if (in_ext_ret_9) { s.lim__discard_granularity ^= (((in_lim__logical_block_size)) ^ in_lim__discard_granularity);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (in_ns__dmrl) { s.lim__max_discard_segments ^= (((in_ns__dmrl)) ^ in_lim__max_discard_segments);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); else
		s.lim__max_discard_segments ^= (((NVME_DSM_MAX_RANGES)) ^ in_lim__max_discard_segments); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((lv_valid_v1_9)) ^ in_ret);
  return s;
}
