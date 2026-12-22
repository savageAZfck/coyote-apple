#include <stdint.h>
#define REQ_BUS_OFF 0
#define REQ_BUS_ON 0
#define REQ_IO_HIGH 0
#define REQ_IO_LOW 0
#define SDHCI_COMMAND 0
#define SDHCI_CTRL_VDD_180 0
#define SDHCI_HOST_CONTROL2 0
#define SDHCI_POWER_CONTROL 0
#define SDHCI_RESET_ALL 0
#define SDHCI_SOFTWARE_RESET 0
#define SDHCI_TRANSFER_MODE 0
#define SDHCI_TRNS_READ 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host__pwr;
  int64_t host__transfer_mode;
  int64_t host__use_cdr;
  int64_t host;
  int64_t host__pwr_irq_flag;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St___sdhci_msm_check_write;
St___sdhci_msm_check_write __sdhci_msm_check_write(St___sdhci_msm_check_write s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host__pwr, int64_t in_host__transfer_mode, int64_t in_host__use_cdr, int64_t in_host, int64_t in_host__pwr_irq_flag, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t val, int64_t reg) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_req_type_v0_0 = 0;  if (((reg) == (SDHCI_HOST_CONTROL2))) {int64_t lv_req_type_v1_1 = ((val & SDHCI_CTRL_VDD_180) ? REQ_IO_LOW :
			REQ_IO_HIGH);   } else { if (((reg) == (SDHCI_SOFTWARE_RESET))) { if (in_host__pwr && (val & SDHCI_RESET_ALL)) {int64_t lv_req_type_v2_2 = (REQ_BUS_OFF);   } else { s.ret ^= (((in_ret)) ^ in_ret); } } else { if (((reg) == (SDHCI_POWER_CONTROL))) {int64_t lv_req_type_v3_3 = (!val ? REQ_BUS_OFF : REQ_BUS_ON);   } else { if (((reg) == (SDHCI_TRANSFER_MODE))) { s.host__transfer_mode ^= (((val)) ^ in_host__transfer_mode); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } else { if (((reg) == (SDHCI_COMMAND))) { if (!in_host__use_cdr) { if ((in_host__transfer_mode & SDHCI_TRNS_READ) &&
		    !in_ext_ret_1) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { in_ext_ret_2;  } } else { s.ret ^= (((in_ret)) ^ in_ret); } } else { s.ret ^= (((in_ret)) ^ in_ret); } } } } } if (lv_req_type_v3_3) { s.host__pwr_irq_flag ^= (((0)) ^ in_host__pwr_irq_flag); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.barrier_seq ^= (((in_barrier_seq + 1)) ^ in_barrier_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((lv_req_type_v3_3)) ^ in_ret);
  return s;
}
