#include "xhci_portli_open_shim.h"
static int xhci_portli_open(struct inode *inode, struct file *file)
{
	return single_open(file, xhci_portli_show, inode->i_private);
}