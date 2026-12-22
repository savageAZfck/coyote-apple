#include <stdint.h>
#define ETIMEDOUT 0
#define MMC_RSP_136 0
#define MMC_RSP_PRESENT 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host__cmd;
  int64_t cmd__flags;
  int64_t cmd__resp;
  int64_t host__base;
  int64_t host__data;
  int64_t cmd__error;
  int64_t cmd__mrq__cmd__retries;
  int64_t host__mmc;
  int64_t cmd__mrq;
  int64_t host__active_request;
  int64_t mmio_in_0;
  int64_t mmio_in_1;
  int64_t mmio_in_2;
  int64_t mmio_in_3;
  int64_t mmio_in_4;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
} St_mmc_davinci_cmd_done;
St_mmc_davinci_cmd_done mmc_davinci_cmd_done(St_mmc_davinci_cmd_done s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host__cmd, int64_t in_cmd__flags, int64_t in_cmd__resp, int64_t in_host__base, int64_t in_host__data, int64_t in_cmd__error, int64_t in_cmd__mrq__cmd__retries, int64_t in_host__mmc, int64_t in_cmd__mrq, int64_t in_host__active_request, int64_t in_mmio_in_0, int64_t in_mmio_in_1, int64_t in_mmio_in_2, int64_t in_mmio_in_3, int64_t in_mmio_in_4, int64_t in_mmio_out_0, int64_t in_mmio_addr_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.host__cmd ^= (((0)) ^ in_host__cmd); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (in_cmd__flags & MMC_RSP_PRESENT) { if (in_cmd__flags & MMC_RSP_136) { in_cmd__resp[3] = in_mmio_in_0; in_cmd__resp[2] = in_mmio_in_1; in_cmd__resp[1] = in_mmio_in_2; in_cmd__resp[0] = in_mmio_in_3;  } else { in_cmd__resp[0] = in_mmio_in_4;  } } else { s.ret ^= (((in_ret)) ^ in_ret); } if (in_host__data == 0 || in_cmd__error) { if (in_cmd__error == -ETIMEDOUT) { s.cmd__mrq__cmd__retries ^= (((0)) ^ in_cmd__mrq__cmd__retries);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.mmio_out_0 ^= (((0)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.host__active_request ^= (((0)) ^ in_host__active_request); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); }
  return s;
}
