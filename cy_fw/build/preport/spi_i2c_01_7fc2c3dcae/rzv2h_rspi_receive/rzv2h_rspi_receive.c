#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t rspi;
  int64_t rspi__bytes_per_word;
  int64_t rxbuf;
  int64_t ext_ret_0;
} St_rzv2h_rspi_receive;
St_rzv2h_rspi_receive rzv2h_rspi_receive(St_rzv2h_rspi_receive s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_rspi, int64_t in_rspi__bytes_per_word, int64_t in_rxbuf, int64_t in_ext_ret_0, int64_t index) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t ret; ret = in_ext_ret_0; if (ret) { s.ret ^= (((ret)) ^ in_ret); } else { if (((in_rspi__bytes_per_word) == (4))) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { if (((in_rspi__bytes_per_word) == (2))) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } } s.ret ^= (((0)) ^ in_ret); }
  return s;
}
