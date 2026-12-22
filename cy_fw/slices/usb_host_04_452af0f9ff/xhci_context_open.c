#include "xhci_context_open_shim.h"
static int xhci_context_open(struct inode *inode, struct file *file)
{
	const struct xhci_file_map *f_map = debugfs_get_aux(file);

	return single_open(file, f_map->show, inode->i_private);
}