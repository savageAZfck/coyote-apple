#include <stdint.h>
#define HCTX_TYPE_POLL 0
#define NVME_CMD_SGL_ALL 0
#define REQ_FAILFAST_DRIVER 0
#define REQ_POLLED 0
#define RQF_QUIET 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t req__q__queuedata;
  int64_t req__head__passthru_err_log_enabled;
  int64_t req__ctrl__passthru_err_log_enabled;
  int64_t req__rq_flags;
  int64_t cmd__common;
  int64_t req__cmd_flags;
  int64_t req__mq_hctx__type;
  int64_t req;
  int64_t req__cmd;
  int64_t cmd;
} St_nvme_init_request;
St_nvme_init_request nvme_init_request(St_nvme_init_request s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_req__q__queuedata, int64_t in_req__head__passthru_err_log_enabled, int64_t in_req__ctrl__passthru_err_log_enabled, int64_t in_req__rq_flags, int64_t in_cmd__common, int64_t in_req__cmd_flags, int64_t in_req__mq_hctx__type, int64_t in_req, int64_t in_req__cmd, int64_t in_cmd) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_logging_enabled_v0_0 = 0;  if (in_req__q__queuedata) { ;int64_t lv_logging_enabled_v1_1 = (in_req__head__passthru_err_log_enabled);   } else {int64_t lv_logging_enabled_v2_2 = (in_req__ctrl__passthru_err_log_enabled);   } if (!lv_logging_enabled_v2_2) { s.req__rq_flags ^= ((((in_req__rq_flags) | (RQF_QUIET))) ^ in_req__rq_flags);  } else { s.ret ^= (((in_ret)) ^ in_ret); } in_cmd__common.flags &= ~NVME_CMD_SGL_ALL; s.req__cmd_flags ^= ((((in_req__cmd_flags) | (REQ_FAILFAST_DRIVER))) ^ in_req__cmd_flags); if (in_req__mq_hctx__type == HCTX_TYPE_POLL) { s.req__cmd_flags ^= ((((in_req__cmd_flags) | (REQ_POLLED))) ^ in_req__cmd_flags);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
