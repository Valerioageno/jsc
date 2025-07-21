/**
 * Function defined in the low-level runtime
 */
declare function console_log(value: number): void;

export function log(value: number): void {
	console_log(value);
}
