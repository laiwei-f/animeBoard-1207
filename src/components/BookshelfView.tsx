import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  ChevronLeft,
  ChevronRight,
  Dices,
  Eye,
  Flame,
  Pencil,
  Plus,
  RotateCw,
  Sparkles,
} from 'lucide-react';
import type { EnrichedAnime, OpenerConfig } from '../types';
import { entryKindLabel, mediaFormatLabel } from '../utils/metrics';
import { getSeriesSwatch } from '../utils/series';
import { ReadLinks } from './ReadLinks';

interface BookshelfViewProps {
  items: EnrichedAnime[];
  selectedId: string;
  locatedId?: string;
  onSelect: (id: string) => void;
  onOpenDetail?: (id: string) => void;
  onEdit: (item: EnrichedAnime) => void;
  onPlusMain: (id: string) => void;
  onPlusLit: (id: string, litKey: 'primary' | 'manga') => void;
  localOpenMode: string;
  openerCfg: OpenerConfig;
  onToast: (msg: string) => void;
}

const ARC_SLOT_CLASSES: Record<number, string> = {
  [-5]: '[transform:translate3d(-552px,126px,-235px)_rotateY(48deg)_scale(0.60)] opacity-30 z-[5]',
  [-4]: '[transform:translate3d(-476px,90px,-175px)_rotateY(39deg)_scale(0.68)] opacity-50 z-10',
  [-3]: '[transform:translate3d(-382px,56px,-118px)_rotateY(30deg)_scale(0.77)] opacity-75 z-[15]',
  [-2]: '[transform:translate3d(-270px,28px,-66px)_rotateY(20deg)_scale(0.86)] opacity-90 z-20',
  [-1]: '[transform:translate3d(-144px,10px,-22px)_rotateY(10deg)_scale(0.95)] opacity-95 z-[25]',
  [0]: '[transform:translate3d(0px,-4px,28px)_rotateY(0deg)_scale(1.08)] opacity-100 z-30',
  [1]: '[transform:translate3d(144px,10px,-22px)_rotateY(-10deg)_scale(0.95)] opacity-95 z-[25]',
  [2]: '[transform:translate3d(270px,28px,-66px)_rotateY(-20deg)_scale(0.86)] opacity-90 z-20',
  [3]: '[transform:translate3d(382px,56px,-118px)_rotateY(-30deg)_scale(0.77)] opacity-75 z-[15]',
  [4]: '[transform:translate3d(476px,90px,-175px)_rotateY(-39deg)_scale(0.68)] opacity-50 z-10',
  [5]: '[transform:translate3d(552px,126px,-235px)_rotateY(-48deg)_scale(0.60)] opacity-30 z-[5]',
};

const MAX_ARC_RADIUS = 5;

function getBookStatusStyle(item: EnrichedAnime): {
  label: string;
  dot: string;
  pillClass: string;
  obiBg: string;
  barColor: string;
} {
  if (item.isMediaOnly) {
    return item.isLitDone
      ? {
          label: '已读完',
          dot: 'bg-emerald-500',
          pillClass: 'bg-emerald-100/90 text-emerald-800 border-emerald-200',
          obiBg: 'from-emerald-50/90 to-teal-50/80 border-emerald-200/70',
          barColor: 'bg-emerald-500',
        }
      : {
          label: mediaFormatLabel(item.mediaFormat),
          dot: 'bg-amber-500',
          pillClass: 'bg-amber-100/90 text-amber-800 border-amber-200',
          obiBg: 'from-amber-50/90 to-orange-50/80 border-amber-200/70',
          barColor: 'bg-amber-500',
        };
  }
  if (item.status === '已看完') {
    return {
      label: '已看完',
      dot: 'bg-indigo-500',
      pillClass: 'bg-indigo-100/90 text-indigo-800 border-indigo-200',
      obiBg: 'from-indigo-50/90 to-violet-50/80 border-indigo-200/70',
      barColor: 'bg-indigo-500',
    };
  }
  if (item.isNotStartedYet) {
    return {
      label: '待开播',
      dot: 'bg-sky-400',
      pillClass: 'bg-sky-100/90 text-sky-800 border-sky-200',
      obiBg: 'from-sky-50/90 to-slate-50/90 border-sky-200/70',
      barColor: 'bg-sky-500',
    };
  }
  if (item.isReadyToBinge) {
    return {
      label: '可开宰',
      dot: 'bg-emerald-500',
      pillClass: 'bg-emerald-100/90 text-emerald-800 border-emerald-200',
      obiBg: 'from-emerald-50/95 to-lime-50/85 border-emerald-200/80',
      barColor: 'bg-emerald-500',
    };
  }
  if (item.status === '追更中') {
    return {
      label: '追更中',
      dot: 'bg-rose-500',
      pillClass: 'bg-rose-100/90 text-rose-700 border-rose-200',
      obiBg: 'from-rose-50/90 to-pink-50/80 border-rose-200/80',
      barColor: 'bg-rose-500',
    };
  }
  if (item.status === '养肥中') {
    return {
      label: '养肥中',
      dot: 'bg-amber-500',
      pillClass: 'bg-amber-100/90 text-amber-800 border-amber-200',
      obiBg: 'from-amber-50/95 to-yellow-50/80 border-amber-200/80',
      barColor: 'bg-amber-500',
    };
  }
  return {
    label: '搁置',
    dot: 'bg-zinc-400',
    pillClass: 'bg-zinc-100 text-zinc-600 border-zinc-200',
    obiBg: 'from-zinc-50 to-stone-50 border-zinc-200/80',
    barColor: 'bg-zinc-500',
  };
}

interface BookArcCardProps {
  item: EnrichedAnime;
  index: number;
  offset: number;
  isPicked: boolean;
  isLocated: boolean;
  onPickCard: (index: number, id: string) => void;
}

const BookArcCard = React.memo<BookArcCardProps>(
  ({ item, index, offset, isPicked, isLocated, onPickCard }) => {
    const slotClass = ARC_SLOT_CLASSES[offset] || ARC_SLOT_CLASSES[0];
    const isCenter = offset === 0;
    const swatch = getSeriesSwatch(item.seriesName);
    const st = getBookStatusStyle(item);
    const tr = item.progressTracks[0];
    const pct = tr && tr.total > 0 ? Math.min(100, Math.round((tr.watched / tr.total) * 100)) : 0;
    const caseTopClass = item.isMediaOnly
      ? 'from-zinc-700 to-zinc-800 border-zinc-900/20'
      : 'from-[#1d4d82] to-[#153a63] border-[#0f2947]/30';

    return (
      <button
        type="button"
        onClick={() => onPickCard(index, item.id)}
        className={`group absolute inset-0 w-full h-full rounded-r-[12px] rounded-l-[5px] bg-[#fcfcfa] border border-r-[3px] border-r-slate-300/80 text-left transition-[transform,opacity] duration-300 ease-out will-change-transform flex flex-col overflow-hidden cursor-pointer ${slotClass} ${
          isCenter
            ? isPicked
              ? 'border-rose-500 ring-2 ring-rose-400/45 shadow-[0_22px_48px_-14px_rgba(244,63,94,0.28)]'
              : isLocated
              ? 'border-indigo-600 ring-2 ring-indigo-500/40 shadow-[0_22px_48px_-14px_rgba(79,70,229,0.25)]'
              : 'border-slate-800/75 shadow-[0_22px_46px_-14px_rgba(15,23,42,0.26)]'
            : 'border-slate-200/90 shadow-md hover:border-slate-400'
        }`}
      >
        {/* Restrained Blu-ray Keep-Case Top Lip */}
        <div
          className={`relative h-[22px] shrink-0 px-2.5 bg-gradient-to-b ${caseTopClass} border-b shadow-[inset_0_1px_0_rgba(255,255,255,0.26)] flex items-center justify-between text-[9.5px] tracking-wider text-white/90`}
        >
          <span className="font-mono-num font-semibold flex items-center gap-1.5">
            <span
              className="inline-block w-2 h-2 rounded-[2px] ring-1 ring-white/30"
              style={{ backgroundColor: swatch }}
            />
            <span>{item.isMediaOnly ? 'BOOK EDITION' : 'BD EDITION'}</span>
          </span>
          {item.groupYear !== '未指定年份' && (
            <span className="font-mono-num text-white/75">{item.groupYear}</span>
          )}
        </div>

        {/* Lower Keep-Case Body: Hollow Cutout Spine + Clean Cover Sleeve */}
        <div className="relative flex-1 min-h-0 flex">
          {/* Spine with Title-Overlaid Hollow Cutout */}
          <div
            className="relative w-8 shrink-0 h-full border-r border-black/10 flex items-center justify-center overflow-hidden"
            style={{ backgroundColor: swatch }}
          >
            {/* Subtle plastic spine sheen */}
            <div
              aria-hidden="true"
              className="pointer-events-none absolute inset-0 bg-[linear-gradient(90deg,rgba(255,255,255,0.24)_0%,rgba(255,255,255,0.02)_42%,rgba(0,0,0,0.16)_100%)]"
            />
            {/* Hollowed-out vertical window cut through the spine to the inner paper */}
            <div className="relative z-10 w-[20px] h-[calc(100%-14px)] rounded-[4px] bg-[#f8f8f5]/94 shadow-[inset_0_1px_3px_rgba(15,23,42,0.22)] ring-1 ring-white/55 flex items-center justify-center py-2 overflow-hidden">
              <span
                className="[writing-mode:vertical-rl] text-[10px] font-bold tracking-[0.06em] text-zinc-900 leading-none max-h-full min-h-0 overflow-hidden text-ellipsis whitespace-nowrap select-none"
                title={item.title}
              >
                {item.title}
              </span>
            </div>
          </div>

          {/* Front Cover Sleeve (clean, airy, lively yet restrained) */}
          <div className="relative flex-1 min-w-0 px-3.5 py-3 flex flex-col justify-between bg-[#fcfcfa] shadow-[inset_7px_0_10px_-8px_rgba(15,23,42,0.22)] overflow-hidden">
            {/* Subtle geometric Blu-ray disc curve motif in background */}
            <div
              aria-hidden="true"
              className="pointer-events-none -right-12 -bottom-12 absolute w-36 h-36 rounded-full border-[10px] opacity-[0.08]"
              style={{ borderColor: swatch }}
            />
            <div
              aria-hidden="true"
              className="pointer-events-none -right-5 -bottom-5 absolute w-16 h-16 rounded-full border border-zinc-900/[0.06]"
            />

            {/* Top Unboxed Metadata + Editorial Title */}
            <div className="relative space-y-2">
              <div className="flex items-center justify-between gap-1.5 text-[10px] text-zinc-500">
                <span className="truncate font-medium">
                  {item.seriesName || '独立作品'}
                </span>
                <span className="shrink-0 text-indigo-600/90 font-medium">
                  {entryKindLabel(item.entryKind)}
                </span>
              </div>

              <h3 className="font-editorial font-bold text-[15px] sm:text-[16px] text-zinc-950 leading-snug line-clamp-3">
                {item.title}
              </h3>

              <div className="flex items-center flex-wrap gap-x-2 gap-y-1 text-[10.5px]">
                <span className="font-semibold text-zinc-700">{st.label}</span>
                {item.isUpdatingToday && (
                  <>
                    <span className="text-zinc-300" aria-hidden="true">·</span>
                    <span className="inline-flex items-center gap-0.5 text-rose-600 font-semibold">
                      <Flame className="w-3 h-3" /> 今日更
                    </span>
                  </>
                )}
                {isPicked && (
                  <>
                    <span className="text-zinc-300" aria-hidden="true">·</span>
                    <span className="inline-flex items-center gap-0.5 text-indigo-600 font-semibold">
                      <Sparkles className="w-3 h-3" /> 随机翻牌
                    </span>
                  </>
                )}
              </div>
            </div>

            {/* Bottom Sleeve Progress & Stock */}
            <div className="relative pt-2.5 border-t border-zinc-200/70 space-y-1.5">
              <div className="flex items-center justify-between text-[10.5px] font-mono-num tabular-nums">
                <span className="font-semibold text-zinc-800">
                  {tr ? `${tr.watched}/${tr.total}${tr.unit || '集'}` : '0/0集'}
                </span>
                {!item.isMediaOnly && item.stockEp > 0 ? (
                  <span className="text-emerald-700 font-semibold">囤 {item.stockEp}</span>
                ) : (
                  <span className="text-zinc-400">{pct}%</span>
                )}
              </div>
              <div className="w-full h-1.5 bg-zinc-200/75 rounded-full overflow-hidden">
                <div
                  className={`h-full rounded-full ${st.barColor}`}
                  style={{ width: `${pct}%` }}
                />
              </div>
            </div>
          </div>
        </div>
      </button>
    );
  }
);

export const BookshelfView: React.FC<BookshelfViewProps> = React.memo(({
  items,
  selectedId,
  locatedId,
  onSelect,
  onOpenDetail,
  onEdit,
  onPlusMain,
  onPlusLit,
  localOpenMode,
  openerCfg,
  onToast,
}) => {
  const [activeIndex, setActiveIndex] = useState(0);
  const [isSpinning, setIsSpinning] = useState(false);
  const [pickedId, setPickedId] = useState<string>('');
  const [unwatchedOnlyPick, setUnwatchedOnlyPick] = useState(false);

  const spinTimersRef = useRef<number[]>([]);
  const wheelLockRef = useRef(0);
  const scrubSyncTimerRef = useRef<number | null>(null);

  const idToIndexMap = useMemo(() => {
    const map = new Map<string, number>();
    for (let i = 0; i < items.length; i++) {
      map.set(items[i].id, i);
    }
    return map;
  }, [items]);

  const unwatchedPoolIndices = useMemo(() => {
    const res: number[] = [];
    for (let i = 0; i < items.length; i++) {
      const it = items[i];
      if (it.status !== '已看完' && !it.isLitDone) {
        res.push(i);
      }
    }
    return res;
  }, [items]);

  const clearSpinTimers = useCallback(() => {
    spinTimersRef.current.forEach((id) => window.clearTimeout(id));
    spinTimersRef.current = [];
  }, []);

  useEffect(() => {
    return () => {
      clearSpinTimers();
      if (scrubSyncTimerRef.current !== null) {
        window.clearTimeout(scrubSyncTimerRef.current);
      }
    };
  }, [clearSpinTimers]);

  // Clamp activeIndex if filtered list shrinks
  useEffect(() => {
    if (items.length === 0) {
      setActiveIndex(0);
      return;
    }
    setActiveIndex((cur) => Math.max(0, Math.min(items.length - 1, cur)));
  }, [items.length]);

  // Sync to locatedId when user clicks "锁定" in inspector (O(1) lookup)
  useEffect(() => {
    if (!locatedId) return;
    const idx = idToIndexMap.get(locatedId);
    if (idx !== undefined) {
      clearSpinTimers();
      setIsSpinning(false);
      setActiveIndex(idx);
    }
  }, [locatedId, idToIndexMap, clearSpinTimers]);

  // Sync when external selection changes cleanly (O(1) lookup)
  useEffect(() => {
    if (isSpinning || !selectedId) return;
    const idx = idToIndexMap.get(selectedId);
    if (idx !== undefined) {
      setActiveIndex(idx);
    }
  }, [selectedId, idToIndexMap, isSpinning]);

  const stepRotate = useCallback(
    (delta: number) => {
      if (items.length === 0) return;
      clearSpinTimers();
      setIsSpinning(false);
      setActiveIndex((cur) => {
        const next = (cur + delta + items.length) % items.length;
        const target = items[next];
        if (target) onSelect(target.id);
        return next;
      });
    },
    [items, onSelect, clearSpinTimers]
  );

  // Keyboard arrow navigation
  useEffect(() => {
    const handleKey = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      if (target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.tagName === 'SELECT')) {
        return;
      }
      if (e.key === 'ArrowLeft') {
        e.preventDefault();
        stepRotate(-1);
      } else if (e.key === 'ArrowRight') {
        e.preventDefault();
        stepRotate(1);
      }
    };
    window.addEventListener('keydown', handleKey);
    return () => window.removeEventListener('keydown', handleKey);
  }, [stepRotate]);

  const handlePickCard = useCallback(
    (idx: number, id: string) => {
      clearSpinTimers();
      setIsSpinning(false);
      setActiveIndex(idx);
      onSelect(id);
    },
    [clearSpinTimers, onSelect]
  );

  const handleSpinRandom = () => {
    if (items.length === 0) return;
    clearSpinTimers();

    const useUnwatched = unwatchedOnlyPick && unwatchedPoolIndices.length > 0;
    if (unwatchedOnlyPick && unwatchedPoolIndices.length === 0) {
      onToast('当前筛选内暂无未看完作品，已自动从全部作品中抽取');
    }

    const poolLen = useUnwatched ? unwatchedPoolIndices.length : items.length;
    let chosenIdx = useUnwatched
      ? unwatchedPoolIndices[Math.floor(Math.random() * poolLen)]
      : Math.floor(Math.random() * poolLen);

    if (poolLen > 1 && chosenIdx === activeIndex) {
      for (let retry = 0; retry < 5 && chosenIdx === activeIndex; retry++) {
        chosenIdx = useUnwatched
          ? unwatchedPoolIndices[Math.floor(Math.random() * poolLen)]
          : Math.floor(Math.random() * poolLen);
      }
    }

    if (items.length === 1) {
      setPickedId(items[0].id);
      onSelect(items[0].id);
      onToast(`随机选中：《${items[0].title}》`);
      return;
    }

    setIsSpinning(true);
    setPickedId('');

    const totalSteps = Math.min(16, Math.max(10, items.length + 5));
    const n = items.length;
    const rawDiff = (chosenIdx - activeIndex + n) % n;
    const minForwardSteps = rawDiff === 0 ? n : rawDiff;
    const extraCycles = Math.max(0, Math.floor((totalSteps - minForwardSteps) / n));
    const stepCount = minForwardSteps + extraCycles * n;

    // Limit intermediate animation frames to ~14 steps max for 60fps even with 5000+ books
    const visualSteps = Math.min(14, stepCount);
    let elapsed = 0;

    for (let v = 1; v <= visualSteps; v++) {
      const progress = v / visualSteps;
      const delay = Math.round(34 + Math.pow(progress, 2.2) * 125);
      elapsed += delay;
      const mappedStep = Math.round((v / visualSteps) * stepCount);
      const idxAtStep = v === visualSteps ? chosenIdx : (activeIndex + mappedStep) % n;
      const isFinal = v === visualSteps;

      const t = window.setTimeout(() => {
        setActiveIndex(idxAtStep);
        if (isFinal) {
          setIsSpinning(false);
          const picked = items[idxAtStep];
          if (picked) {
            setPickedId(picked.id);
            onSelect(picked.id);
            onToast(`转动书架选中：《${picked.title}》`);
          }
        }
      }, elapsed);
      spinTimersRef.current.push(t);
    }
  };

  // Strict O(1) 11-slot viewport virtualization regardless of whether items has 20 or 5,000 entries
  const arcSlots = useMemo(() => {
    const n = items.length;
    if (n === 0) return [];
    const maxOffset = Math.min(MAX_ARC_RADIUS, Math.floor((n - 1) / 2));
    const slots: Array<{ item: EnrichedAnime; index: number; offset: number }> = [];
    const seen = new Set<number>();

    for (let d = -maxOffset; d <= maxOffset; d++) {
      const idx = (activeIndex + d + n) % n;
      if (seen.has(idx)) continue;
      seen.add(idx);
      slots.push({ item: items[idx], index: idx, offset: d });
    }

    if (n <= MAX_ARC_RADIUS * 2 && n % 2 === 0) {
      const extraOffset = maxOffset + 1;
      if (extraOffset <= MAX_ARC_RADIUS) {
        const idx = (activeIndex + extraOffset + n) % n;
        if (!seen.has(idx)) {
          slots.push({ item: items[idx], index: idx, offset: extraOffset });
        }
      }
    }

    return slots;
  }, [items, activeIndex]);

  const focusedItem = items[activeIndex] || items[0] || null;
  if (!focusedItem) return null;

  const focusedTrack = focusedItem.progressTracks[0];
  const focusedCanPlus = focusedTrack && focusedTrack.watched < focusedTrack.total;
  const focusedSwatch = getSeriesSwatch(focusedItem.seriesName);
  const focusedStatus = getBookStatusStyle(focusedItem);

  return (
    <div className="space-y-5 max-w-6xl mx-auto">
      {/* Top Action Strip: Curved Bookshelf Spin & Filter */}
      <div className="bg-white border border-zinc-200/90 rounded-2xl px-4 sm:px-6 py-3.5 flex items-center justify-between flex-wrap gap-3 shadow-xs">
        <div className="flex items-center gap-3 min-w-0">
          <div className="w-8 h-8 rounded-xl bg-gradient-to-br from-rose-500 via-amber-500 to-orange-500 text-white flex items-center justify-center shrink-0 shadow-xs">
            <Sparkles className="w-4 h-4" />
          </div>
          <div className="min-w-0">
            <div className="text-sm font-semibold text-zinc-900">弧形书架巡礼</div>
            <div className="text-[11px] text-zinc-500 truncate">
              共陈列 <span className="font-mono-num text-zinc-800 font-medium">{items.length}</span> 部作品 ·
              支持点击书脊、滚轮、底部滑条或 ← / → 转动浏览
            </div>
          </div>
        </div>

        <div className="flex items-center gap-2.5 flex-wrap">
          <label className="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg bg-zinc-50 border border-zinc-200 text-xs text-zinc-700 cursor-pointer select-none hover:bg-zinc-100 transition-colors">
            <input
              type="checkbox"
              checked={unwatchedOnlyPick}
              onChange={(e) => setUnwatchedOnlyPick(e.target.checked)}
              className="rounded border-zinc-300"
            />
            <span>仅抽未看完</span>
          </label>

          <button
            type="button"
            onClick={handleSpinRandom}
            className="inline-flex items-center gap-2 px-4 py-2 rounded-xl bg-gradient-to-r from-indigo-600 via-violet-600 to-rose-600 hover:from-indigo-500 hover:to-rose-500 text-white text-xs font-semibold shadow-sm hover:shadow transition-all cursor-pointer active:scale-[0.98]"
          >
            <Dices className={`w-4 h-4 ${isSpinning ? 'animate-spin' : ''}`} />
            <span>{isSpinning ? '书架转动挑选…' : '一键转动书架 · 随机挑一部'}</span>
          </button>
        </div>
      </div>

      {/* 3D Curved Bookshelf Stage */}
      <div
        onWheel={(e) => {
          const now = Date.now();
          if (now - wheelLockRef.current < 80) return;
          const delta = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
          if (Math.abs(delta) < 12) return;
          wheelLockRef.current = now;
          stepRotate(delta > 0 ? 1 : -1);
        }}
        className="relative bg-gradient-to-b from-[#fffdf9] via-[#f7f4ec] to-[#ece6d8] border border-amber-200/60 rounded-2xl overflow-hidden select-none min-h-[385px] sm:min-h-[430px] flex flex-col justify-between shadow-inner"
      >
        {/* Warm Studio Gallery Radial Glow & Ambient Corner Accents */}
        <div
          aria-hidden="true"
          className="pointer-events-none absolute inset-0 bg-[radial-gradient(circle_at_50%_42%,rgba(255,255,255,0.95),rgba(254,243,199,0.22)_45%,transparent_72%)]"
        />

        {/* Curved Wooden & Brass Shelf Arc Backdrop */}
        <svg
          viewBox="0 0 1200 220"
          preserveAspectRatio="none"
          aria-hidden="true"
          className="pointer-events-none absolute inset-x-0 bottom-10 w-full h-44 opacity-90"
        >
          <path
            d="M 24 28 Q 600 190 1176 28"
            fill="none"
            stroke="#cfc5b2"
            strokeWidth="12"
            strokeLinecap="round"
          />
          <path
            d="M 24 24 Q 600 186 1176 24"
            fill="none"
            stroke="#ffffff"
            strokeWidth="2.5"
            strokeLinecap="round"
          />
          <path
            d="M 80 12 Q 600 156 1120 12"
            fill="none"
            stroke="#dfd8c8"
            strokeWidth="1.5"
            strokeDasharray="6 6"
          />
        </svg>

        {/* Left & Right Arc Navigation Buttons */}
        {items.length > 1 && (
          <>
            <button
              type="button"
              onClick={() => stepRotate(-1)}
              aria-label="向左转动书架"
              className="absolute left-3 top-1/2 -translate-y-1/2 z-40 w-9 h-9 rounded-full bg-white/95 border border-zinc-200 shadow-md text-zinc-700 hover:text-zinc-950 hover:scale-105 transition-transform flex items-center justify-center"
            >
              <ChevronLeft className="w-4 h-4" />
            </button>
            <button
              type="button"
              onClick={() => stepRotate(1)}
              aria-label="向右转动书架"
              className="absolute right-3 top-1/2 -translate-y-1/2 z-40 w-9 h-9 rounded-full bg-white/95 border border-zinc-200 shadow-md text-zinc-700 hover:text-zinc-950 hover:scale-105 transition-transform flex items-center justify-center"
            >
              <ChevronRight className="w-4 h-4" />
            </button>
          </>
        )}

        {/* 3D Perspective Stage */}
        <div className="relative flex-1 flex items-center justify-center [perspective:1250px] pt-6 pb-10">
          <div className="relative w-[184px] sm:w-[206px] h-[270px] sm:h-[292px] [transform-style:preserve-3d]">
            {arcSlots.map(({ item, index, offset }) => (
              <BookArcCard
                key={item.id}
                item={item}
                index={index}
                offset={offset}
                isPicked={item.id === pickedId}
                isLocated={item.id === locatedId}
                onPickCard={handlePickCard}
              />
            ))}
          </div>
        </div>

        {/* Bottom Scrubber Bar */}
        <div className="relative z-30 px-5 py-2.5 bg-white/90 border-t border-amber-200/50 flex items-center justify-between gap-4 text-xs text-zinc-500">
          <span className="font-mono-num shrink-0">
            第 <strong className="text-zinc-900">{activeIndex + 1}</strong> / {items.length} 部
          </span>
          <input
            type="range"
            min={0}
            max={Math.max(0, items.length - 1)}
            value={activeIndex}
            onChange={(e) => {
              const nextIdx = Number(e.target.value);
              clearSpinTimers();
              setIsSpinning(false);
              setActiveIndex(nextIdx);
              if (scrubSyncTimerRef.current !== null) {
                window.clearTimeout(scrubSyncTimerRef.current);
              }
              scrubSyncTimerRef.current = window.setTimeout(() => {
                if (items[nextIdx]) onSelect(items[nextIdx].id);
              }, 75);
            }}
            className="flex-1 max-w-md accent-indigo-600 cursor-pointer"
            aria-label="滑动定位书架作品"
          />
          <button
            type="button"
            onClick={handleSpinRandom}
            className="inline-flex items-center gap-1 text-[11px] font-medium text-indigo-700 hover:text-indigo-900 shrink-0"
          >
            <RotateCw className={`w-3 h-3 ${isSpinning ? 'animate-spin' : ''}`} />
            <span>换一部</span>
          </button>
        </div>
      </div>

      {/* Focused Spotlight Detail & Quick Actions */}
      <div className="bg-white border border-zinc-200/90 rounded-2xl p-4 sm:p-5 flex flex-col md:flex-row md:items-center justify-between gap-4 shadow-xs">
        <div className="flex items-start gap-3.5 min-w-0">
          <div
            className="w-2 self-stretch rounded-full shrink-0"
            style={{ backgroundColor: focusedSwatch }}
          />
          <div className="min-w-0 space-y-1.5">
            <div className="flex items-center flex-wrap gap-2">
              <h3 className="font-editorial text-lg font-bold text-zinc-950 truncate">
                {focusedItem.title}
              </h3>
              <span
                className={`inline-flex items-center gap-1 px-2 py-0.5 rounded-md border text-[11px] font-medium ${focusedStatus.pillClass}`}
              >
                <span className={`w-1.5 h-1.5 rounded-full ${focusedStatus.dot}`} />
                {focusedStatus.label}
              </span>
              {focusedItem.id === pickedId && (
                <span className="inline-flex items-center gap-1 px-2 py-0.5 rounded-md bg-rose-500 text-white text-[11px] font-medium">
                  <Sparkles className="w-3 h-3" /> 刚才随机抽中
                </span>
              )}
            </div>

            <div className="flex items-center flex-wrap gap-2 text-xs text-zinc-500">
              <span>{focusedItem.seriesName || '独立作品'}</span>
              <span>·</span>
              <span className="text-indigo-700 font-medium">{entryKindLabel(focusedItem.entryKind)}</span>
              <span>·</span>
              <span className="font-mono-num text-zinc-700">
                {focusedTrack ? `${focusedTrack.watched}/${focusedTrack.total}${focusedTrack.unit || '集'}` : '0/0集'}
              </span>
              {!focusedItem.isMediaOnly && focusedItem.stockEp > 0 && (
                <>
                  <span>·</span>
                  <span className="text-emerald-700 font-medium font-mono-num">囤 {focusedItem.stockEp} 集</span>
                </>
              )}
            </div>

            {focusedItem.storyTimelineDesc && (
              <p className="text-xs text-zinc-600 line-clamp-2">{focusedItem.storyTimelineDesc}</p>
            )}
          </div>
        </div>

        <div className="flex items-center flex-wrap gap-2 shrink-0">
          {focusedItem.resolvedLinks.length > 0 && (
            <ReadLinks
              links={focusedItem.resolvedLinks}
              fallbackLabel={focusedItem.isMediaOnly ? '阅读' : '观看'}
              localOpenMode={localOpenMode}
              openerCfg={openerCfg}
              onToast={onToast}
              maxVisible={2}
              onLinkSelect={() => onSelect(focusedItem.id)}
            />
          )}

          {focusedCanPlus && (
            <button
              type="button"
              onClick={() => {
                if (focusedItem.isMediaOnly) {
                  onPlusLit(focusedItem.id, focusedTrack.litKey || 'primary');
                } else {
                  onPlusMain(focusedItem.id);
                }
              }}
              className="inline-flex items-center gap-1 px-2.5 py-1.5 text-xs font-medium bg-emerald-50 text-emerald-700 border border-emerald-200 rounded-lg hover:bg-emerald-600 hover:text-white transition-colors"
            >
              <Plus className="w-3.5 h-3.5" />1{focusedTrack.unit || '集'}
            </button>
          )}

          <button
            type="button"
            onClick={() => (onOpenDetail ? onOpenDetail(focusedItem.id) : onSelect(focusedItem.id))}
            className="inline-flex items-center gap-1 px-2.5 py-1.5 text-xs font-medium bg-zinc-50 text-zinc-700 border border-zinc-200 rounded-lg hover:bg-zinc-100 transition-colors"
          >
            <Eye className="w-3.5 h-3.5 text-rose-600" /> 详情
          </button>

          <button
            type="button"
            onClick={() => onEdit(focusedItem)}
            className="inline-flex items-center gap-1 px-2.5 py-1.5 text-xs font-medium bg-zinc-900 text-white rounded-lg hover:bg-zinc-800 transition-colors"
          >
            <Pencil className="w-3.5 h-3.5 text-sky-400" /> 编辑
          </button>
        </div>
      </div>
    </div>
  );
});
