#include <stdint.h>
#define NVME_HOST_MEM_ENABLE 0
#define NVME_HOST_MEM_RETURN 0
#define SZ_1M 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev__ctrl;
  int64_t dev;
  int64_t dev__host_mem_descs;
  int64_t dev__host_mem_size;
  int64_t dev__nr_host_mem_descs;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
} St_nvme_setup_host_mem;
St_nvme_setup_host_mem nvme_setup_host_mem(St_nvme_setup_host_mem s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev__ctrl, int64_t in_dev, int64_t in_dev__host_mem_descs, int64_t in_dev__host_mem_size, int64_t in_dev__nr_host_mem_descs, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t max = (int64_t)max_host_mem_size_mb * SZ_1M; int64_t preferred = (int64_t)in_dev__ctrl.hmpre * 4096; int64_t min = (int64_t)in_dev__ctrl.hmmin * 4096;int64_t lv_enable_bits_v0_0 = NVME_HOST_MEM_ENABLE;  int64_t ret; if (!in_dev__ctrl.hmpre) { s.ret ^= (((0)) ^ in_ret); } else { preferred = in_ext_ret_0; if (min > max) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { if (in_dev__host_mem_descs) { if (in_dev__host_mem_size >= min) {int64_t lv_enable_bits_v1_1 = ((lv_enable_bits_v0_0) | (NVME_HOST_MEM_RETURN));   } else { in_ext_ret_1;  } } else { s.ret ^= (((in_ret)) ^ in_ret); } if (!in_dev__host_mem_descs) { if (in_ext_ret_2) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); ret = in_ext_ret_3; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((ret)) ^ in_ret); } } else { ret = in_ext_ret_3; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((ret)) ^ in_ret); } } }
  return s;
}
