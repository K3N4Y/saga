export function UserMessage({ children }: { children: string }) {
  return (
    <div className="flex justify-end">
      <p className="max-w-[85%] rounded-3xl bg-paper-shade px-5 py-3 text-[15px] leading-6 whitespace-pre-wrap text-ink">
        {children}
      </p>
    </div>
  );
}
