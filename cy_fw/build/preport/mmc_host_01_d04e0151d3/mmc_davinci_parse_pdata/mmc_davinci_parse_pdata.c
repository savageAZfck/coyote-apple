#include <stdint.h>
#define EINVAL 0
#define EPROBE_DEFER 0
#define MMC_CAP_4_BIT_DATA 0
#define MMC_CAP_8_BIT_DATA 0
#define MMC_CAP_NEEDS_POLL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t mmc;
  int64_t mmc__nr_sg;
  int64_t host__nr_sg;
  int64_t mmc__wires;
  int64_t mmc__caps;
  int64_t mmc__f_min;
  int64_t mmc__f_max;
  int64_t mmc__max_freq;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_mmc_davinci_parse_pdata;
St_mmc_davinci_parse_pdata mmc_davinci_parse_pdata(St_mmc_davinci_parse_pdata s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_mmc, int64_t in_mmc__nr_sg, int64_t in_host__nr_sg, int64_t in_mmc__wires, int64_t in_mmc__caps, int64_t in_mmc__f_min, int64_t in_mmc__f_max, int64_t in_mmc__max_freq, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ; int64_t ret; if (!in_mmc) { s.ret ^= (((-EINVAL)) ^ in_ret); } else { host = in_ext_ret_0; if (!host) { s.ret ^= (((-EINVAL)) ^ in_ret); } else { if (in_mmc && in_mmc__nr_sg) { s.host__nr_sg ^= (((in_mmc__nr_sg - 1)) ^ in_host__nr_sg);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (in_mmc && (in_mmc__wires == 4 || in_mmc__wires == 0)) { s.mmc__caps ^= ((((in_mmc__caps) | (MMC_CAP_4_BIT_DATA))) ^ in_mmc__caps);  } else { s.ret ^= (((in_ret)) ^ in_ret); } if (in_mmc && (in_mmc__wires == 8)) { s.mmc__caps ^= ((((in_mmc__caps) | ((MMC_CAP_4_BIT_DATA | MMC_CAP_8_BIT_DATA)))) ^ in_mmc__caps);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.mmc__f_min ^= (((312500)) ^ in_mmc__f_min); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.mmc__f_max ^= (((25000000)) ^ in_mmc__f_max); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (in_mmc && in_mmc__max_freq) { s.mmc__f_max ^= (((in_mmc__max_freq)) ^ in_mmc__f_max);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (in_mmc && in_mmc__caps) { s.mmc__caps ^= ((((in_mmc__caps) | (in_mmc__caps))) ^ in_mmc__caps);  } else { s.ret ^= (((in_ret)) ^ in_ret); } ret = in_ext_ret_1; if (ret == -EPROBE_DEFER) { s.ret ^= (((ret)) ^ in_ret); } else { if (ret) { s.mmc__caps ^= ((((in_mmc__caps) | (MMC_CAP_NEEDS_POLL))) ^ in_mmc__caps);  } else { s.ret ^= (((in_ret)) ^ in_ret); } ret = in_ext_ret_2; if (ret == -EPROBE_DEFER) { s.ret ^= (((ret)) ^ in_ret); } else { s.ret ^= (((0)) ^ in_ret); } } } }
  return s;
}
