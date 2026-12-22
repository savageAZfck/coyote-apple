#include <stdint.h>
#define FEATURE_HOST_NOTIFY 0
#define IRQ_HANDLED 0
#define IRQ_NONE 0
#define PCI_STATUS_INTERRUPT 0
#define SMBHSTSTS_BYTE_DONE 0
#define SMBHSTSTS_INTR 0
#define SMBHSTSTS_SMBALERT_STS 0
#define SMBSLVSTS_HST_NTFY_STS 0
#define STATUS_ERROR_FLAGS 0
#define STATUS_FLAGS 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev_id__pci_dev;
  int64_t dev_id__features;
  int64_t dev_id;
  int64_t dev_id__status;
  int64_t dev_id__done;
  int64_t ext_ret_0;
  int64_t mmio_in_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t mmio_in_1;
  int64_t ext_ret_3;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
} St_i801_isr;
St_i801_isr i801_isr(St_i801_isr s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev_id__pci_dev, int64_t in_dev_id__features, int64_t in_dev_id, int64_t in_dev_id__status, int64_t in_dev_id__done, int64_t in_ext_ret_0, int64_t in_mmio_in_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_mmio_in_1, int64_t in_ext_ret_3, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t irq) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_pcists_v0_0 = 0; int64_t lv_status_v0_1 = 0;  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (!(lv_pcists_v0_0 & PCI_STATUS_INTERRUPT)) { s.ret ^= (((IRQ_NONE)) ^ in_ret); } else { if (in_dev_id__features & FEATURE_HOST_NOTIFY) {int64_t lv_status_v1_2 = (in_mmio_in_0);  if (lv_status_v1_2 & SMBSLVSTS_HST_NTFY_STS) { s.ret ^= (((in_ext_ret_1)) ^ in_ret); } else {int64_t lv_status_v2_3 = (in_mmio_in_1);  if ((lv_status_v2_3 & (SMBHSTSTS_BYTE_DONE | STATUS_ERROR_FLAGS)) == SMBHSTSTS_BYTE_DONE) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); }int64_t lv_status_v3_4 = ((lv_status_v2_3) & (STATUS_FLAGS | SMBHSTSTS_SMBALERT_STS));  s.mmio_out_0 ^= (((lv_status_v3_4)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq);int64_t lv_status_v4_5 = ((lv_status_v3_4) & (STATUS_ERROR_FLAGS | SMBHSTSTS_INTR));  if (lv_status_v4_5) { s.dev_id__status ^= (((lv_status_v4_5 & STATUS_ERROR_FLAGS)) ^ in_dev_id__status); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((IRQ_HANDLED)) ^ in_ret); } } else {int64_t lv_status_v5_6 = (in_mmio_in_1);  if ((lv_status_v5_6 & (SMBHSTSTS_BYTE_DONE | STATUS_ERROR_FLAGS)) == SMBHSTSTS_BYTE_DONE) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); }int64_t lv_status_v6_7 = ((lv_status_v5_6) & (STATUS_FLAGS | SMBHSTSTS_SMBALERT_STS));  s.mmio_out_0 ^= (((lv_status_v6_7)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq);int64_t lv_status_v7_8 = ((lv_status_v6_7) & (STATUS_ERROR_FLAGS | SMBHSTSTS_INTR));  if (lv_status_v7_8) { s.dev_id__status ^= (((lv_status_v7_8 & STATUS_ERROR_FLAGS)) ^ in_dev_id__status); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((IRQ_HANDLED)) ^ in_ret); } }
  return s;
}
