declare function gc_alloc(value: number): number; // returns ptr-as-i64
declare function gc_read(ptr: number): number;
declare function gc_init(): void;

export function init(): void {
		gc_init()
}
export function alloc(value: any): number {
		return gc_alloc(value)
}

export function read(ptr: number): number {
		return gc_read(ptr)
}
