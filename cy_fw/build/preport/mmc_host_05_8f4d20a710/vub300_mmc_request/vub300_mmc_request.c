#include <stdint.h>
#define ENODEV 0
#define ENOMEDIUM 0
#define ESHUTDOWN 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t req__cmd;
  int64_t mmc__interface;
  int64_t cmd__error;
  int64_t mmc;
  int64_t req;
  int64_t mmc__card_powered;
  int64_t mmc__card_present;
  int64_t mmc__usb_transport_fail;
  int64_t mmc__kref;
  int64_t mmc__cmd_mutex;
  int64_t mmc__inactivity_timer;
  int64_t cmd__opcode;
  int64_t mmc__cmd;
  int64_t mmc__req;
  int64_t mmc__data;
  int64_t mmc__datasize;
  int64_t req__blksz;
  int64_t req__blocks;
  int64_t ext_ret_0;
} St_vub300_mmc_request;
St_vub300_mmc_request vub300_mmc_request(St_vub300_mmc_request s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_req__cmd, int64_t in_mmc__interface, int64_t in_cmd__error, int64_t in_mmc, int64_t in_req, int64_t in_mmc__card_powered, int64_t in_mmc__card_present, int64_t in_mmc__usb_transport_fail, int64_t in_mmc__kref, int64_t in_mmc__cmd_mutex, int64_t in_mmc__inactivity_timer, int64_t in_cmd__opcode, int64_t in_mmc__cmd, int64_t in_mmc__req, int64_t in_mmc__data, int64_t in_mmc__datasize, int64_t in_req__blksz, int64_t in_req__blocks, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

struct mmc_command *cmd = in_req__cmd; ; if (!in_mmc__interface) { s.cmd__error ^= (((-ESHUTDOWN)) ^ in_cmd__error); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { ; if (!in_mmc__card_powered) { s.cmd__error ^= (((-ENOMEDIUM)) ^ in_cmd__error); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { if (!in_mmc__card_present) { s.cmd__error ^= (((-ENOMEDIUM)) ^ in_cmd__error); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { if (in_mmc__usb_transport_fail) { s.cmd__error ^= (((in_mmc__usb_transport_fail)) ^ in_cmd__error); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { if (!in_mmc__interface) { s.cmd__error ^= (((-ENODEV)) ^ in_cmd__error); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (in_cmd__opcode == 52 &&
		    in_ext_ret_0) { s.cmd__error ^= (((0)) ^ in_cmd__error); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); } else { s.mmc__cmd ^= (((cmd)) ^ in_mmc__cmd); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.mmc__req ^= (((in_req)) ^ in_mmc__req); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.mmc__data ^= (((in_req)) ^ in_mmc__data); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (in_req) { s.mmc__datasize ^= (((in_req__blksz * in_req__blocks)) ^ in_mmc__datasize);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); else
				s.mmc__datasize ^= (((0)) ^ in_mmc__datasize); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } } } } } }
  return s;
}
