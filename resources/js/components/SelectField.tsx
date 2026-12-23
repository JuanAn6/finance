import { Field } from '@base-ui/react/field';
import { Select } from '@base-ui/react/select';

interface Props {
    label: string;
    name: string;
    items: { value: string; label: string }[];
    defaultValue?: string;
    value?: string;
    error?: string;
    onChange?: (value: string) => void;
}

export default function SelectField({ label, name, items, defaultValue, value, error, onChange }: Props) {
    return (
        <Field.Root name={name} invalid={Boolean(error)} className="flex flex-col gap-1.5">
            <Select.Root
                items={items}
                defaultValue={defaultValue}
                value={value}
                onValueChange={(next) => next !== null && onChange?.(next)}
            >
                <Select.Label className="cursor-default text-sm font-medium">{label}</Select.Label>
                <Select.Trigger className="flex h-10 w-full items-center justify-between rounded-lg border border-slate-300 bg-white px-3 text-base select-none focus-visible:border-slate-900 focus-visible:outline-1 focus-visible:outline-slate-900 data-popup-open:border-slate-900 sm:text-sm">
                    <Select.Value className="truncate" />
                    <Select.Icon className="shrink-0 text-slate-500">
                        <svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" aria-hidden>
                            <path d="m4 6 4 4 4-4" strokeWidth="1.5" />
                        </svg>
                    </Select.Icon>
                </Select.Trigger>
                <Select.Portal>
                    <Select.Positioner className="z-10" sideOffset={4} alignItemWithTrigger={false}>
                        <Select.Popup className="w-(--anchor-width) rounded-lg border border-slate-200 bg-white text-slate-900 shadow-lg transition-opacity duration-100 data-ending-style:opacity-0 data-starting-style:opacity-0">
                            <Select.List className="max-h-(--available-height) overflow-y-auto p-1">
                                {items.map((item) => (
                                    <Select.Item
                                        key={item.value}
                                        value={item.value}
                                        className="flex h-9 cursor-default items-center justify-between rounded-md px-2 text-sm outline-none select-none data-highlighted:bg-slate-100"
                                    >
                                        <Select.ItemText className="truncate">{item.label}</Select.ItemText>
                                        <Select.ItemIndicator>
                                            <svg
                                                width="16"
                                                height="16"
                                                viewBox="0 0 16 16"
                                                fill="none"
                                                stroke="currentColor"
                                                aria-hidden
                                            >
                                                <path d="m3 8.5 3.5 3.5L13 5" strokeWidth="1.5" />
                                            </svg>
                                        </Select.ItemIndicator>
                                    </Select.Item>
                                ))}
                            </Select.List>
                        </Select.Popup>
                    </Select.Positioner>
                </Select.Portal>
            </Select.Root>
            <Field.Error match={Boolean(error)} className="text-sm text-red-700">
                {error}
            </Field.Error>
        </Field.Root>
    );
}
