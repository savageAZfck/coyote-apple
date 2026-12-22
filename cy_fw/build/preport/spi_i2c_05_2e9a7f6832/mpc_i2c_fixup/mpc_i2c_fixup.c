#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t i2c;
  int64_t i2c__base;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
  int64_t mmio_in_0;
  int64_t mmio_in_1;
  int64_t mmio_in_2;
} St_mpc_i2c_fixup;
St_mpc_i2c_fixup mpc_i2c_fixup(St_mpc_i2c_fixup s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_i2c, int64_t in_i2c__base, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t in_mmio_in_0, int64_t in_mmio_in_1, int64_t in_mmio_in_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_k_v0_0 = 0; int64_t lv_flags_v0_1 = 0;  for(lv_k_v0_0 = 9; lv_k_v0_0; lv_k_v0_0--) {
		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
		s.mmio_out_0 ^= (((0)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); /* clear any status bits */
		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); /* START */
		in_mmio_in_0; /* init xfer */
		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); /* let it hit the bus */
		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); /* should not be delayed further */
		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); /* delay SDA */
		in_mmio_in_1;
		if(lv_k_v0_0 != 1)
			s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
		s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);
	} s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); in_mmio_in_2; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
