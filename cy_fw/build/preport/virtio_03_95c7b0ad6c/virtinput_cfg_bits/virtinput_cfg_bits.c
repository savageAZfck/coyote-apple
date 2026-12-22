#include <stdint.h>
#define VIRTIO_INPUT_CFG_EV_BITS 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t vi;
  int64_t vi__vdev;
  int64_t bits;
  int64_t vi__idev__evbit;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_virtinput_cfg_bits;
St_virtinput_cfg_bits virtinput_cfg_bits(St_virtinput_cfg_bits s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_vi, int64_t in_vi__vdev, int64_t in_bits, int64_t in_vi__idev__evbit, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t select, int64_t subsel, int64_t bitcount) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_bit_v0_0 = 0;  ;int64_t lv_bytes_v0_1 = 0; int64_t lv_bytes_v1_2 = (in_ext_ret_0);  if (!lv_bytes_v1_2) { s.ret ^= (((0)) ^ in_ret); } else { if (bitcount > lv_bytes_v1_2 * 8) { bitcount = lv_bytes_v1_2 * 8;  } else { s.ret ^= (((in_ret)) ^ in_ret); } virtio_bits = in_ext_ret_1; if (!virtio_bits) { s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); for(lv_bit_v0_0 = 0; lv_bit_v0_0 < bitcount; lv_bit_v0_0++) {
		if(virtio_bits[lv_bit_v0_0 / 8] & (1 << (lv_bit_v0_0 % 8)))
			s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
	} s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (select == VIRTIO_INPUT_CFG_EV_BITS) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } } }
  return s;
}
