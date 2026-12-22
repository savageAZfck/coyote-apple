#include <stdint.h>
#define NVME_CMBMSC_CRE 0
#define NVME_CMBSZ_RDS 0
#define NVME_CMBSZ_SQS 0
#define NVME_CMBSZ_WDS 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev__cmb_size;
  int64_t dev__ctrl;
  int64_t dev__bar;
  int64_t dev__cmbsz;
  int64_t dev__cmbloc;
  int64_t dev;
  int64_t dev__cmb_use_sqes;
  int64_t ext_ret_0;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
  int64_t mmio_in_0;
  int64_t mmio_in_1;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
  int64_t ext_ret_5;
  int64_t ext_ret_6;
  int64_t ext_ret_7;
  int64_t ext_ret_8;
  int64_t ext_ret_9;
  int64_t ext_ret_10;
  int64_t ext_ret_11;
  int64_t ext_ret_12;
  int64_t ext_ret_13;
  int64_t ext_ret_14;
  int64_t ext_ret_15;
} St_nvme_map_cmb;
St_nvme_map_cmb nvme_map_cmb(St_nvme_map_cmb s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev__cmb_size, int64_t in_dev__ctrl, int64_t in_dev__bar, int64_t in_dev__cmbsz, int64_t in_dev__cmbloc, int64_t in_dev, int64_t in_dev__cmb_use_sqes, int64_t in_ext_ret_0, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t in_mmio_in_0, int64_t in_mmio_in_1, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t in_ext_ret_5, int64_t in_ext_ret_6, int64_t in_ext_ret_7, int64_t in_ext_ret_8, int64_t in_ext_ret_9, int64_t in_ext_ret_10, int64_t in_ext_ret_11, int64_t in_ext_ret_12, int64_t in_ext_ret_13, int64_t in_ext_ret_14, int64_t in_ext_ret_15) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_size_v0_0 = 0; int64_t lv_offset_v0_1 = 0; int64_t lv_bar_size_v0_2 = 0;  ;int64_t lv_bar_v0_3 = 0;  if (in_dev__cmb_size) { s.ret ^= (((0)) ^ in_ret); } else { if (in_ext_ret_0) { s.mmio_out_0 ^= (((NVME_CMBMSC_CRE)) ^ in_mmio_out_0);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.dev__cmbsz ^= (((in_mmio_in_0)) ^ in_dev__cmbsz); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (!in_dev__cmbsz) { s.ret ^= (((0)) ^ in_ret); } else { s.dev__cmbloc ^= (((in_mmio_in_1)) ^ in_dev__cmbloc); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);int64_t lv_size_v1_4 = (in_ext_ret_1 * in_ext_ret_2); int64_t lv_offset_v1_5 = (in_ext_ret_3 * in_ext_ret_4); int64_t lv_bar_v1_6 = (in_ext_ret_5); int64_t lv_bar_size_v1_7 = (in_ext_ret_6);  if (lv_offset_v1_5 > lv_bar_size_v1_7) { s.ret ^= (((0)) ^ in_ret); } else {int64_t lv_size_v2_8 = (in_ext_ret_7);  if (!in_ext_ret_9 ||
	    !in_ext_ret_12) { s.ret ^= (((0)) ^ in_ret); } else { if (in_ext_ret_13) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } if (in_ext_ret_15) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { s.dev__cmb_size ^= (((lv_size_v2_8)) ^ in_dev__cmb_size); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.dev__cmb_use_sqes ^= (((use_cmb_sqes && (in_dev__cmbsz & NVME_CMBSZ_SQS))) ^ in_dev__cmb_use_sqes); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if ((in_dev__cmbsz & (NVME_CMBSZ_WDS | NVME_CMBSZ_RDS)) ==
			(NVME_CMBSZ_WDS | NVME_CMBSZ_RDS)) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } } } } } }
  return s;
}
