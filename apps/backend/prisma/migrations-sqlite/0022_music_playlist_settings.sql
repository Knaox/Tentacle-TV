-- Générée par `pnpm db:migration music_playlist_settings` (prisma migrate diff). Ne se retouche plus une fois publiée.
-- CreateTable
CREATE TABLE "music_playlist_settings" (
    "playlistId" TEXT NOT NULL PRIMARY KEY,
    "newTracks" TEXT NOT NULL,
    "updatedAt" DATETIME NOT NULL
);
