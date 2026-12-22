#include "airoha_an7583_get_dev_from_sport_shim.h"
static int airoha_an7583_get_dev_from_sport(struct airoha_qdma_desc *desc,
					    u16 *port, u16 *dev)
{
	u32 sport = FIELD_GET(QDMA_ETH_RXMSG_SPORT_MASK,
			      le32_to_cpu(READ_ONCE(desc->msg1)));

	*dev = 0;
	switch (sport) {
	case 0x10 ... 0x14:
		*port = 0; /* GDM1 */
		break;
	case 0x2 ... 0x4:
		*port = sport - 1;
		break;
	case HSGMII_LAN_7583_ETH_SRCPORT:
		*port = 2; /* GDM3 */
		break;
	case HSGMII_LAN_7583_USB_SRCPORT:
		*dev = 1;
		fallthrough;
	case HSGMII_LAN_7583_PCIE_SRCPORT:
		*port = 3; /* GDM4 */
		break;
	default:
		return -EINVAL;
	}

	return 0;
}