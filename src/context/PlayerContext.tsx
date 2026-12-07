import React, { createContext, useCallback, useContext, useState } from 'react';
import type { LinkItem, OpenerConfig } from '../types';
import { InAppPlayerModal } from '../components/InAppPlayerModal';

export interface PlayerSession {
  title: string;
  links: LinkItem[];
  initialIndex: number;
}

interface PlayerContextValue {
  openInAppPlayer: (session: PlayerSession) => void;
  closeInAppPlayer: () => void;
}

const PlayerContext = createContext<PlayerContextValue | null>(null);

export const PlayerProvider: React.FC<{
  children: React.ReactNode;
  localOpenMode: string;
  openerCfg: OpenerConfig;
  onToast: (msg: string) => void;
}> = ({ children, localOpenMode, openerCfg, onToast }) => {
  const [session, setSession] = useState<PlayerSession | null>(null);

  const openInAppPlayer = useCallback((next: PlayerSession) => {
    setSession(next);
  }, []);

  const closeInAppPlayer = useCallback(() => {
    setSession(null);
  }, []);

  return (
    <PlayerContext.Provider value={{ openInAppPlayer, closeInAppPlayer }}>
      {children}
      {session && (
        <InAppPlayerModal
          session={session}
          localOpenMode={localOpenMode}
          openerCfg={openerCfg}
          onClose={closeInAppPlayer}
          onToast={onToast}
        />
      )}
    </PlayerContext.Provider>
  );
};

export function useInAppPlayer(): PlayerContextValue | null {
  return useContext(PlayerContext);
}
