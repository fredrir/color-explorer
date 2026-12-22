import { cn } from "@lib/utils";
import { memo } from "react";

const sections = [
  { label: "Orders", count: 4 },
  { label: "Papers" },
  { label: "Inks" },
  { label: "Customers" },
];

const orders = [
  { title: "Field guide", detail: "1,200 copies", due: "Friday", done: 80 },
  { title: "Exhibition poster", detail: "300 copies", due: "Monday", done: 55 },
  { title: "Seed catalog", detail: "4,500 copies", due: "21 March", done: 30 },
  { title: "Tide tables", detail: "800 copies", due: "2 April", done: 10 },
];

function Sidebar() {
  return (
    <div className="flex w-36 shrink-0 flex-col gap-0.5 border-r border-sample-border bg-sample-surface p-3 text-body @xl:w-44 @xl:text-sm">
      <p className="px-2.5 pt-2 pb-4 font-semibold">Halden Press</p>
      {sections.map(({ label, count }, index) => (
        <div
          key={label}
          className={cn(
            "flex h-8 items-center justify-between rounded-md px-2.5",
            index === 0
              ? "bg-sample-background font-medium outline -outline-offset-1 outline-sample-border"
              : "text-sample-muted",
          )}
        >
          {label}
          {count && (
            <span className="rounded-full bg-sample-primary px-1.5 text-xs font-semibold text-sample-on-primary tabular-nums">
              {count}
            </span>
          )}
        </div>
      ))}
    </div>
  );
}

function OrderRow({ title, detail, due, done }: (typeof orders)[number]) {
  return (
    <div className="flex items-center gap-4 px-4 py-3 not-last:border-b not-last:border-sample-border">
      <div className="min-w-0 flex-1">
        <p className="truncate font-medium">{title}</p>
        <p className="truncate text-body text-sample-muted">{detail}</p>
      </div>
      <div className="h-1.5 w-14 overflow-hidden rounded-full bg-sample-border @xl:w-24">
        <div
          className="h-full rounded-full bg-sample-primary"
          style={{ width: `${done}%` }}
        />
      </div>
      <p className="hidden w-16 text-right text-body text-sample-muted @xl:block">
        {due}
      </p>
    </div>
  );
}

export const UiSpecimen = memo(function UiSpecimen() {
  return (
    <div className="flex h-full text-sm text-sample-text">
      <Sidebar />
      <div className="flex min-w-0 flex-1 flex-col gap-5 p-5 @xl:p-6">
        <div className="flex items-center gap-2">
          <h3 className="flex-1 text-xl font-semibold tracking-tight @xl:text-2xl">
            Orders
          </h3>
          <span className="rounded-md border border-sample-border px-3 py-1.5 font-medium">
            Export
          </span>
          <span className="rounded-md bg-sample-primary px-3 py-1.5 font-medium text-sample-on-primary">
            New order
          </span>
        </div>
        <div className="rounded-lg border border-sample-border bg-sample-surface">
          {orders.map((order) => (
            <OrderRow key={order.title} {...order} />
          ))}
        </div>
      </div>
    </div>
  );
});
