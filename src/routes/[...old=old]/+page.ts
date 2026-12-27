// An address of the menu before this one: it leads to where the page is now, with what stands after its "?".
import { redirect } from "@sveltejs/kit";
import { nowAt } from "$lib/moved";

export const load = ({ url }) => redirect(308, nowAt(url.pathname + url.search));
