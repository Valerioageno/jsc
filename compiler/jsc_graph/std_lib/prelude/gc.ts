declare function gc_alloc(value: number): number; // returns ptr-as-i64
declare function gc_read(ptr: number): number;
declare function gc_init(val: number): number;

export function init(val: number): number {
		return gc_init(val)
}
export function alloc(value: number): number {
		return gc_alloc(value)
}

export function read(ptr: number): number {
		return gc_read(ptr)
}
