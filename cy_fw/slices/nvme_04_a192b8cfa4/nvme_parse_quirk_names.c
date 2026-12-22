#include "nvme_parse_quirk_names_shim.h"
static int nvme_parse_quirk_names(char *quirk_str, struct quirk_entry *entry)
{
	int i;
	size_t field_len;
	bool disabled, found;
	char *p = quirk_str, *field;

	while ((field = strsep(&p, ",")) && *field) {
		disabled = false;
		found = false;

		if (*field == '^') {
			/* Skip the '^' character */
			disabled = true;
			field++;
		}

		field_len = strlen(field);
		for (i = 0; i < 32; i++) {
			unsigned int bit = 1U << i;
			char *q_name = nvme_quirk_name(bit);
			size_t q_len = strlen(q_name);

			if (!strcmp(q_name, "unknown"))
				break;

			if (!strcmp(q_name, field) &&
				    q_len == field_len) {
				if (disabled)
					entry->disabled_quirks |= bit;
				else
					entry->enabled_quirks |= bit;
				found = true;
				break;
			}
		}

		if (!found) {
			pr_err("nvme: unrecognized quirk %s\n", field);
			return -EINVAL;
		}
	}
	return 0;
}