#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t a__uuid;
  int64_t b__uuid;
  int64_t a__nguid;
  int64_t b__nguid;
  int64_t a__eui64;
  int64_t b__eui64;
  int64_t a__csi;
  int64_t b__csi;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_nvme_ns_ids_equal;
St_nvme_ns_ids_equal nvme_ns_ids_equal(St_nvme_ns_ids_equal s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_a__uuid, int64_t in_b__uuid, int64_t in_a__nguid, int64_t in_b__nguid, int64_t in_a__eui64, int64_t in_b__eui64, int64_t in_a__csi, int64_t in_b__csi, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.ret ^= (((in_ext_ret_0 &&
		in_ext_ret_1 == 0 &&
		in_ext_ret_2 == 0 &&
		in_a__csi == in_b__csi)) ^ in_ret);
  return s;
}
