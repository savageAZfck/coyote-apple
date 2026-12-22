#include "nvme_set_app_tag_shim.h"
static void nvme_set_app_tag(struct request *req, struct nvme_command *cmnd)
{
	cmnd->rw.lbat = cpu_to_le16(bio_integrity(req->bio)->app_tag);
	cmnd->rw.lbatm = cpu_to_le16(0xffff);
}