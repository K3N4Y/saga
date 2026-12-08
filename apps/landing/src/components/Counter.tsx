import { useState } from 'react';

export default function Counter() {
  const [count, setCount] = useState(0);

  return (
    <button
      type="button"
      onClick={() => setCount(count + 1)}
      className="rounded-lg bg-white px-4 py-2 font-medium text-neutral-950 transition hover:bg-neutral-200"
    >
      Clicks: {count}
    </button>
  );
}
