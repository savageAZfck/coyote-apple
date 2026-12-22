#include "nvme_parse_quirk_entry_shim.h"
static int nvme_parse_quirk_entry(char *s, struct quirk_entry *entry)
{
	char *field;

	field = strsep(&s, ":");
	if (!field || kstrtou16(field, 16, &entry->vendor_id))
		return -EINVAL;

	field = strsep(&s, ":");
	if (!field || kstrtou16(field, 16, &entry->dev_id))
		return -EINVAL;

	field = strsep(&s, ":");
	if (!field)
		return -EINVAL;

	return nvme_parse_quirk_names(field, entry);
}