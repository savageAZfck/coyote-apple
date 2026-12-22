#include <stdint.h>
#define HUB_CHAR_COMMON_OCPM 0
#define HUB_CHAR_INDV_PORT_LPSM 0
#define USB_DT_HUB 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t desc;
  int64_t desc__bDescriptorType;
  int64_t desc__bDescLength;
  int64_t desc__wHubCharacteristics;
  int64_t desc__bNbrPorts;
} St_hub_descriptor;
St_hub_descriptor hub_descriptor(St_hub_descriptor s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_desc, int64_t in_desc__bDescriptorType, int64_t in_desc__bDescLength, int64_t in_desc__wHubCharacteristics, int64_t in_desc__bNbrPorts) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.desc__bDescriptorType ^= (((USB_DT_HUB)) ^ in_desc__bDescriptorType); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.desc__bDescLength ^= (((9)) ^ in_desc__bDescLength); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.desc__wHubCharacteristics ^= ((((HUB_CHAR_INDV_PORT_LPSM |
						HUB_CHAR_COMMON_OCPM))) ^ in_desc__wHubCharacteristics); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.desc__bNbrPorts ^= (((1)) ^ in_desc__bNbrPorts); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); 
  return s;
}
