#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t achan__mlen;
  int64_t chan_shmem__mlen;
  int64_t achan__poll_completion;
  int64_t chan_shmem__poll_completion;
  int64_t achan__id;
  int64_t chan_shmem__id;
  int64_t achan__qlen;
  int64_t chan_shmem__qlen;
  int64_t achan__tx__base;
  int64_t achan;
  int64_t chan_shmem__rx_base;
  int64_t achan__tx__rear;
  int64_t chan_shmem__rx_rear;
  int64_t achan__tx__front;
  int64_t chan_shmem__rx_front;
  int64_t achan__rx__base;
  int64_t chan_shmem__tx_base;
  int64_t achan__rx__rear;
  int64_t chan_shmem__tx_rear;
  int64_t achan__rx__front;
  int64_t chan_shmem__tx_front;
  int64_t achan__acpm__dev;
  int64_t mmio_in_0;
  int64_t mmio_in_1;
  int64_t mmio_in_2;
  int64_t mmio_in_3;
  int64_t mmio_in_4;
  int64_t mmio_in_5;
  int64_t mmio_in_6;
  int64_t mmio_in_7;
  int64_t mmio_in_8;
  int64_t mmio_in_9;
} St_acpm_chan_shmem_get_params;
St_acpm_chan_shmem_get_params acpm_chan_shmem_get_params(St_acpm_chan_shmem_get_params s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_achan__mlen, int64_t in_chan_shmem__mlen, int64_t in_achan__poll_completion, int64_t in_chan_shmem__poll_completion, int64_t in_achan__id, int64_t in_chan_shmem__id, int64_t in_achan__qlen, int64_t in_chan_shmem__qlen, int64_t in_achan__tx__base, int64_t in_achan, int64_t in_chan_shmem__rx_base, int64_t in_achan__tx__rear, int64_t in_chan_shmem__rx_rear, int64_t in_achan__tx__front, int64_t in_chan_shmem__rx_front, int64_t in_achan__rx__base, int64_t in_chan_shmem__tx_base, int64_t in_achan__rx__rear, int64_t in_chan_shmem__tx_rear, int64_t in_achan__rx__front, int64_t in_chan_shmem__tx_front, int64_t in_achan__acpm__dev, int64_t in_mmio_in_0, int64_t in_mmio_in_1, int64_t in_mmio_in_2, int64_t in_mmio_in_3, int64_t in_mmio_in_4, int64_t in_mmio_in_5, int64_t in_mmio_in_6, int64_t in_mmio_in_7, int64_t in_mmio_in_8, int64_t in_mmio_in_9) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ; s.achan__mlen ^= (((in_mmio_in_0)) ^ in_achan__mlen); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.achan__poll_completion ^= (((in_mmio_in_1)) ^ in_achan__poll_completion); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.achan__id ^= (((in_mmio_in_2)) ^ in_achan__id); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.achan__qlen ^= (((in_mmio_in_3)) ^ in_achan__qlen); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.achan__tx__base ^= (((in_achan + in_mmio_in_4)) ^ in_achan__tx__base); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.achan__tx__rear ^= (((in_achan + in_mmio_in_5)) ^ in_achan__tx__rear); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.achan__tx__front ^= (((in_achan + in_mmio_in_6)) ^ in_achan__tx__front); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.achan__rx__base ^= (((in_achan + in_mmio_in_7)) ^ in_achan__rx__base); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.achan__rx__rear ^= (((in_achan + in_mmio_in_8)) ^ in_achan__rx__rear); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.achan__rx__front ^= (((in_achan + in_mmio_in_9)) ^ in_achan__rx__front); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
