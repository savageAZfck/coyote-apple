#include <stdint.h>
#define NVME_QUIRK_FORCE_NO_SIMPLE_SUSPEND 0
#define NVME_QUIRK_NO_APST 0
#define NVME_QUIRK_NO_DEEPEST_PS 0
#define NVME_QUIRK_SIMPLE_SUSPEND 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t pdev__vendor;
  int64_t pdev__device;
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
  int64_t ext_ret_10;
  int64_t ext_ret_11;
  int64_t ext_ret_12;
  int64_t ext_ret_13;
  int64_t ext_ret_14;
  int64_t ext_ret_15;
  int64_t ext_ret_16;
  int64_t ext_ret_17;
  int64_t ext_ret_18;
  int64_t ext_ret_19;
} St_check_vendor_combination_bug;
St_check_vendor_combination_bug check_vendor_combination_bug(St_check_vendor_combination_bug s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_pdev__vendor, int64_t in_pdev__device, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t in_ext_ret_5, int64_t in_ext_ret_6, int64_t in_ext_ret_7, int64_t in_ext_ret_8, int64_t in_ext_ret_9, int64_t in_ext_ret_10, int64_t in_ext_ret_11, int64_t in_ext_ret_12, int64_t in_ext_ret_13, int64_t in_ext_ret_14, int64_t in_ext_ret_15, int64_t in_ext_ret_16, int64_t in_ext_ret_17, int64_t in_ext_ret_18, int64_t in_ext_ret_19) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (in_pdev__vendor == 0x144d && in_pdev__device == 0xa802) { if (in_ext_ret_0 &&
		    (in_ext_ret_1 ||
		     in_ext_ret_2)) { s.ret ^= (((NVME_QUIRK_NO_DEEPEST_PS)) ^ in_ret); } else { if (in_ext_ret_19) { s.ret ^= (((NVME_QUIRK_NO_APST)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } } } else { if (in_pdev__vendor == 0x144d && in_pdev__device == 0xa804) { if (in_ext_ret_3 &&
		    (in_ext_ret_4 ||
		     in_ext_ret_5)) { s.ret ^= (((NVME_QUIRK_NO_APST)) ^ in_ret); } else { if (in_ext_ret_19) { s.ret ^= (((NVME_QUIRK_NO_APST)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } } } else { if ((in_pdev__vendor == 0x144d && (in_pdev__device == 0xa801 ||
		    in_pdev__device == 0xa808 || in_pdev__device == 0xa809)) ||
		   (in_pdev__vendor == 0x1e0f && in_pdev__device == 0x0001)) { if ((in_ext_ret_6) &&
		     in_ext_ret_7) { s.ret ^= (((NVME_QUIRK_SIMPLE_SUSPEND)) ^ in_ret); } else { if (in_ext_ret_19) { s.ret ^= (((NVME_QUIRK_NO_APST)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } } } else { if (in_pdev__vendor == 0x2646 && (in_pdev__device == 0x2263 ||
		   in_pdev__device == 0x500f)) { if (in_ext_ret_8 ||
		    in_ext_ret_9 ||
		    in_ext_ret_10 ||
		    in_ext_ret_11) { s.ret ^= (((NVME_QUIRK_FORCE_NO_SIMPLE_SUSPEND)) ^ in_ret); } else { if (in_ext_ret_19) { s.ret ^= (((NVME_QUIRK_NO_APST)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } } } else { if (in_pdev__vendor == 0x144d && in_pdev__device == 0xa80d) { if (in_ext_ret_12 ||
		    in_ext_ret_13 ||
		    in_ext_ret_14 ||
		    in_ext_ret_15 ||
		    in_ext_ret_16 ||
		    in_ext_ret_17 ||
		    in_ext_ret_18) { s.ret ^= (((NVME_QUIRK_FORCE_NO_SIMPLE_SUSPEND)) ^ in_ret); } else { if (in_ext_ret_19) { s.ret ^= (((NVME_QUIRK_NO_APST)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } } } else { if (in_ext_ret_19) { s.ret ^= (((NVME_QUIRK_NO_APST)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } } } } } }
  return s;
}
