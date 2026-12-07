import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  ChevronLeft,
  ChevronRight,
  Dices,
  Eye,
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
  [-5]: '[transform:translate3d(-540px,124px,-230px)_rotateY(48deg)_scale(0.60)] opacity-25 z-[5]',
  [-4]: '[transform:translate3d(-468px,88px,-170px)_rotateY(39deg)_scale(0.68)] opacity-45 z-10',
  [-3]: '[transform:translate3d(-376px,54px,-115px)_rotateY(30deg)_scale(0.77)] opacity-70 z-[15]',
  [-2]: '[transform:translate3d(-266px,26px,-65px)_rotateY(20deg)_scale(0.86)] opacity-85 z-20',
  [-1]: '[transform:translate3d(-140px,9px,-22px)_rotateY(10deg)_scale(0.95)] opacity-95 z-[25]',
  [0]: '[transform:translate3d(0px,0px,24px)_rotateY(0deg)_scale(1.06)] opacity-100 z-30',
  [1]: '[transform:translate3d(140px,9px,-22px)_rotateY(-10deg)_scale(0.95)] opacity-95 z-[25]',
  [2]: '[transform:translate3d(266px,26px,-65px)_rotateY(-20deg)_scale(0.86)] opacity-85 z-20',
  [3]: '[transform:translate3d(376px,54px,-115px)_rotateY(-30deg)_scale(0.77)] opacity-70 z-[15]',
  [4]: '[transform:translate3d(468px,88px,-170px)_rotateY(-39deg)_scale(0.68)] opacity-45 z-10',
  [5]: '[transform:translate3d(540px,124px,-230px)_rotateY(-48deg)_scale(0.60)] opacity-25 z-[5]',
};

const MAX_ARC_RADIUS = 5;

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

  const clearSpinTimers = useCallback(() => {
    spinTimersRef.current.forEach((id) => window.clearTimeout(id));
    spinTimersRef.current = [];
  }, []);

  useEffect(() => {
    return () => clearSpinTimers();
  }, [clearSpinTimers]);

  // Clamp activeIndex if filtered list shrinks
  useEffect(() => {
    if (items.length === 0) {
      setActiveIndex(0);
      return;
    }
    setActiveIndex((cur) => Math.max(0, Math.min(items.length - 1, cur)));
  }, [items.length]);

  // Sync to locatedId when user clicks "锁定" in inspector
  useEffect(() => {
    if (!locatedId) return;
    const idx = items.findIndex((x) => x.id === locatedId);
    if (idx >= 0) {
      clearSpinTimers();
      setIsSpinning(false);
      setActiveIndex(idx);
    }
  }, [locatedId, items, clearSpinTimers]);

  // Sync when external selection changes cleanly (if not mid-spin)
  useEffect(() => {
    if (isSpinning || !selectedId) return;
    const idx = items.findIndex((x) => x.id === selectedId);
    if (idx >= 0) {
      setActiveIndex(idx);
    }
  }, [selectedId, items, isSpinning]);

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

  const handleSpinRandom = () => {
    if (items.length === 0) return;
    clearSpinTimers();

    const poolIndices = items
      .map((item, idx) => ({ item, idx }))
      .filter(({ item }) => !unwatchedOnlyPick || (item.status !== '已看完' && !item.isLitDone))
      .map(({ idx }) => idx);

    const effectivePool = poolIndices.length > 0 ? poolIndices : items.map((_, i) => i);
    if (unwatchedOnlyPick && poolIndices.length === 0) {
      onToast('当前筛选内暂无未看完作品，已自动从全部作品中抽取');
    }

    let chosenIdx = effectivePool[Math.floor(Math.random() * effectivePool.length)];
    if (effectivePool.length > 1 && chosenIdx === activeIndex) {
      const altPool = effectivePool.filter((i) => i !== activeIndex);
      chosenIdx = altPool[Math.floor(Math.random() * altPool.length)];
    }

    if (items.length === 1) {
      setPickedId(items[0].id);
      onSelect(items[0].id);
      onToast(`随机选中：《${items[0].title}》`);
      return;
    }

    setIsSpinning(true);
    setPickedId('');

    const totalSteps = Math.min(18, Math.max(10, items.length + 6));
    const n = items.length;
    const rawDiff = (chosenIdx - activeIndex + n) % n;
    const minForwardSteps = rawDiff === 0 ? n : rawDiff;
    const extraCycles = Math.max(0, Math.floor((totalSteps - minForwardSteps) / n));
    const stepCount = minForwardSteps + extraCycles * n;

    let elapsed = 0;
    for (let s = 1; s <= stepCount; s++) {
      const progress = s / stepCount;
      const delay = Math.round(38 + Math.pow(progress, 2.3) * 145);
      elapsed += delay;
      const idxAtStep = (activeIndex + s) % n;
      const isFinal = s === stepCount;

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

  // Compute unique visible slots around activeIndex (max 11 cards rendered regardless of dataset size)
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

    // If even number of small items <= 10, optionally add the opposite item on right side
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

  const statusMeta = (item: EnrichedAnime): { label: string; dot: string; tone: string } => {
    if (item.isMediaOnly) {
      return item.isLitDone
        ? { label: '已读完', dot: 'bg-emerald-500', tone: 'text-emerald-700' }
        : { label: mediaFormatLabel(item.mediaFormat), dot: 'bg-amber-500', tone: 'text-amber-700' };
    }
    if (item.status === '已看完') return { label: '已看完', dot: 'bg-indigo-500', tone: 'text-indigo-700' };
    if (item.isNotStartedYet) return { label: '待开播', dot: 'bg-zinc-400', tone: 'text-zinc-500' };
    if (item.isReadyToBinge) return { label: '可开宰', dot: 'bg-emerald-500', tone: 'text-emerald-700' };
    if (item.status === '追更中') return { label: '追更中', dot: 'bg-rose-500', tone: 'text-rose-600' };
    if (item.status === '养肥中') return { label: '养肥中', dot: 'bg-amber-500', tone: 'text-amber-700' };
    return { label: '搁置', dot: 'bg-zinc-300', tone: 'text-zinc-500' };
  };

  const focusedStatus = statusMeta(focusedItem);

  return (
    <div className="space-y-5 max-w-6xl mx-auto">
      {/* Top Action Strip: Curved Bookshelf Spin & Filter */}
      <div className="bg-white border border-zinc-200/90 rounded-2xl px-4 sm:px-6 py-3.5 flex items-center justify-between flex-wrap gap-3 shadow-xs">
        <div className="flex items-center gap-3 min-w-0">
          <div className="w-8 h-8 rounded-xl bg-gradient-to-br from-rose-500 to-amber-500 text-white flex items-center justify-center shrink-0 shadow-xs">
            <Sparkles className="w-4 h-4" />
          </div>
          <div className="min-w-0">
            <div className="text-sm font-semibold text-zinc-900">弧形书架巡礼</div>
            <div className="text-[11px] text-zinc-500 truncate">
              共陈列 <span className="font-mono-num text-zinc-800 font-medium">{items.length}</span> 部作品 ·
              支持点击书脊、滚轮或方向键 ← / → 转动浏览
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
          if (now - wheelLockRef.current < 90) return;
          const delta = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
          if (Math.abs(delta) < 12) return;
          wheelLockRef.current = now;
          stepRotate(delta > 0 ? 1 : -1);
        }}
        className="relative bg-gradient-to-b from-[#fbfbfa] via-[#f4f3ef] to-[#eceae4] border border-zinc-200/90 rounded-2xl overflow-hidden select-none min-h-[370px] sm:min-h-[415px] flex flex-col justify-between"
      >
        {/* Subtle Curved Wooden Shelf Arc SVG Backdrop */}
        <svg
          viewBox="0 0 1200 220"
          preserveAspectRatio="none"
          aria-hidden="true"
          className="pointer-events-none absolute inset-x-0 bottom-10 w-full h-44 opacity-80"
        >
          <path
            d="M 30 25 Q 600 185 1170 25"
            fill="none"
            stroke="#d4cfc4"
            strokeWidth="10"
            strokeLinecap="round"
          />
          <path
            d="M 30 22 Q 600 182 1170 22"
            fill="none"
            stroke="#ffffff"
            strokeWidth="2"
            strokeLinecap="round"
          />
          <path
            d="M 70 10 Q 600 155 1130 10"
            fill="none"
            stroke="#e4e0d8"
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
              className="absolute left-3 top-1/2 -translate-y-1/2 z-40 w-9 h-9 rounded-full bg-white/90 backdrop-blur-sm border border-zinc-200 shadow-md text-zinc-700 hover:text-zinc-950 hover:scale-105 transition-all flex items-center justify-center"
            >
              <ChevronLeft className="w-4 h-4" />
            </button>
            <button
              type="button"
              onClick={() => stepRotate(1)}
              aria-label="向右转动书架"
              className="absolute right-3 top-1/2 -translate-y-1/2 z-40 w-9 h-9 rounded-full bg-white/90 backdrop-blur-sm border border-zinc-200 shadow-md text-zinc-700 hover:text-zinc-950 hover:scale-105 transition-all flex items-center justify-center"
            >
              <ChevronRight className="w-4 h-4" />
            </button>
          </>
        )}

        {/* 3D Perspective Stage */}
        <div className="relative flex-1 flex items-center justify-center [perspective:1200px] pt-5 pb-10">
          <div className="relative w-[176px] sm:w-[196px] h-[258px] sm:h-[278px] [transform-style:preserve-3d]">
            {arcSlots.map(({ item, index, offset }) => {
              const slotClass = ARC_SLOT_CLASSES[offset] || ARC_SLOT_CLASSES[0];
              const isCenter = offset === 0;
              const isPicked = item.id === pickedId;
              const isLocated = item.id === locatedId;
              const swatch = getSeriesSwatch(item.seriesName);
              const st = statusMeta(item);
              const tr = item.progressTracks[0];
              const pct = tr && tr.total > 0 ? Math.min(100, Math.round((tr.watched / tr.total) * 100)) : 0;

              return (
                <button
                  key={item.id}
                  type="button"
                  onClick={() => {
                    clearSpinTimers();
                    setIsSpinning(false);
                    setActiveIndex(index);
                    onSelect(item.id);
                  }}
                  className={`absolute inset-0 w-full h-full rounded-r-xl rounded-l-md bg-white border text-left transition-all duration-300 ease-out flex overflow-hidden cursor-pointer ${slotClass} ${
                    isCenter
                      ? isPicked
                        ? 'border-rose-500 ring-2 ring-rose-400/50 shadow-2xl'
                        : isLocated
                        ? 'border-indigo-600 ring-2 ring-indigo-500/40 shadow-2xl'
                        : 'border-zinc-900 shadow-2xl'
                      : 'border-zinc-200/90 shadow-md hover:border-zinc-400'
                  }`}
                >
                  {/* Hardcover Book Spine Accent Strip */}
                  <div
                    className="w-3 shrink-0 h-full border-r border-black/10"
                    style={{ backgroundColor: swatch }}
                  />

                  {/* Book Cover Content */}
                  <div className="flex-1 min-w-0 p-3.5 flex flex-col justify-between bg-gradient-to-br from-white to-zinc-50/70">
                    <div>
                      <div className="flex items-center justify-between gap-1 text-[10px] text-zinc-500">
                        <span className="truncate font-medium">
                          {item.seriesName || '独立作品'}
                        </span>
                        {item.groupYear !== '未指定年份' && (
                          <span className="font-mono-num shrink-0 text-zinc-400">{item.groupYear}</span>
                        )}
                      </div>

                      <div className="mt-1 flex items-center gap-1.5 text-[10px]">
                        <span className="font-medium text-indigo-700">{entryKindLabel(item.entryKind)}</span>
                        <span className="text-zinc-300">·</span>
                        <span className={`inline-flex items-center gap-1 font-medium ${st.tone}`}>
                          <span className={`w-1.5 h-1.5 rounded-full ${st.dot}`} />
                          {st.label}
                        </span>
                      </div>

                      <h3 className="mt-2.5 font-editorial font-bold text-[15px] sm:text-base text-zinc-950 leading-snug line-clamp-3">
                        {item.title}
                      </h3>

                      {isPicked && (
                        <div className="mt-2 inline-flex items-center gap-1 px-1.5 py-0.5 rounded bg-rose-50 text-rose-600 border border-rose-200 text-[10px] font-semibold">
                          <Sparkles className="w-2.5 h-2.5" /> 随机选中
                        </div>
                      )}
                    </div>

                    <div className="space-y-2">
                      <p className="text-[11px] text-zinc-500 leading-relaxed line-clamp-2 min-h-[30px]">
                        {item.storyTimelineDesc || item.seriesPartLabel || '点击查看分集详情与追番记录'}
                      </p>

                      <div className="space-y-1 pt-1 border-t border-zinc-100">
                        <div className="flex items-center justify-between text-[10px] font-mono-num text-zinc-500">
                          <span>{tr ? `${tr.watched}/${tr.total}${tr.unit || '集'}` : '0/0集'}</span>
                          <span>{pct}%</span>
                        </div>
                        <div className="w-full h-1 bg-zinc-100 rounded-full overflow-hidden">
                          <div
                            className="h-full bg-zinc-900 rounded-full transition-all"
                            style={{ width: `${pct}%` }}
                          />
                        </div>
                      </div>
                    </div>
                  </div>
                </button>
              );
            })}
          </div>
        </div>

        {/* Bottom Scrubber Bar */}
        <div className="relative z-30 px-5 py-2.5 bg-white/80 backdrop-blur-sm border-t border-zinc-200/70 flex items-center justify-between gap-4 text-xs text-zinc-500">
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
              if (items[nextIdx]) onSelect(items[nextIdx].id);
            }}
            className="flex-1 max-w-md accent-zinc-900 cursor-pointer"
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
            className="w-1.5 self-stretch rounded-full shrink-0"
            style={{ backgroundColor: focusedSwatch }}
          />
          <div className="min-w-0 space-y-1.5">
            <div className="flex items-center flex-wrap gap-2">
              <h3 className="font-editorial text-lg font-bold text-zinc-950 truncate">
                {focusedItem.title}
              </h3>
              <span className={`inline-flex items-center gap-1 text-xs font-medium ${focusedStatus.tone}`}>
                <span className={`w-1.5 h-1.5 rounded-full ${focusedStatus.dot}`} />
                {focusedStatus.label}
              </span>
              {focusedItem.id === pickedId && (
                <span className="inline-flex items-center gap-1 px-2 py-0.5 rounded-md bg-rose-50 text-rose-600 border border-rose-200 text-[11px] font-medium">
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
