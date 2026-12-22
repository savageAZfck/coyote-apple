#include <stdint.h>
#define NVME_QUIRK_STRIPE_SIZE 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ns__quirks;
  int64_t ns__max_hw_sectors;
  int64_t ns__head;
  int64_t id__noiob;
  int64_t ns__disk;
  int64_t ns__disk__disk_name;
  int64_t ns__disk__queue;
  int64_t lim__chunk_sectors;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
  int64_t ext_ret_5;
} St_nvme_set_chunk_sectors;
St_nvme_set_chunk_sectors nvme_set_chunk_sectors(St_nvme_set_chunk_sectors s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ns__quirks, int64_t in_ns__max_hw_sectors, int64_t in_ns__head, int64_t in_id__noiob, int64_t in_ns__disk, int64_t in_ns__disk__disk_name, int64_t in_ns__disk__queue, int64_t in_lim__chunk_sectors, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t in_ext_ret_5) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_iob_v0_0 = 0;  if ((in_ns__quirks & NVME_QUIRK_STRIPE_SIZE) &&
	    in_ext_ret_0) {int64_t lv_iob_v1_1 = (in_ns__max_hw_sectors);   } else {int64_t lv_iob_v2_2 = (in_ext_ret_1);   } if (!lv_iob_v2_2) { s.ret ^= (((0)) ^ in_ret); } else { if (!in_ext_ret_2) { if (in_ext_ret_3) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((0)) ^ in_ret); } else { if (in_ext_ret_4) { if (in_ext_ret_5) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((0)) ^ in_ret); } else { s.lim__chunk_sectors ^= (((lv_iob_v2_2)) ^ in_lim__chunk_sectors); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } } }
  return s;
}
