-- Générée par `pnpm db:migration music_suggestions` (prisma migrate diff). Ne se retouche plus une fois publiée.
-- CreateTable
CREATE TABLE "music_playlist_enrich" (
    "userId" TEXT NOT NULL,
    "playlistId" TEXT NOT NULL,
    "enabled" BOOLEAN NOT NULL,
    "suggestionsJson" TEXT NOT NULL,
    "recentJson" TEXT NOT NULL,
    "drawnAt" DATETIME,
    "updatedAt" DATETIME NOT NULL,

    PRIMARY KEY ("userId", "playlistId")
);

-- CreateTable
CREATE TABLE "music_suggestion_blocks" (
    "userId" TEXT NOT NULL,
    "trackKey" TEXT NOT NULL,
    "identity" TEXT NOT NULL,
    "createdAt" DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,

    PRIMARY KEY ("userId", "trackKey")
);

-- CreateIndex
CREATE INDEX "music_playlist_enrich_playlistId_idx" ON "music_playlist_enrich"("playlistId");
