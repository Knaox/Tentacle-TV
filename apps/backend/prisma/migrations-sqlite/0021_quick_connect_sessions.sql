-- Générée par `pnpm db:migration quick_connect_sessions` (prisma migrate diff). Ne se retouche plus une fois publiée.
-- CreateTable
CREATE TABLE "quick_connect_sessions" (
    "id" TEXT NOT NULL PRIMARY KEY,
    "jellyfinUserId" TEXT NOT NULL,
    "username" TEXT NOT NULL,
    "deviceName" TEXT NOT NULL,
    "kind" TEXT NOT NULL,
    "origin" TEXT NOT NULL,
    "jellyfinDeviceId" TEXT NOT NULL,
    "tokenHash" TEXT NOT NULL,
    "createdAt" DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- CreateIndex
CREATE UNIQUE INDEX "quick_connect_sessions_jellyfinDeviceId_key" ON "quick_connect_sessions"("jellyfinDeviceId");

-- CreateIndex
CREATE UNIQUE INDEX "quick_connect_sessions_tokenHash_key" ON "quick_connect_sessions"("tokenHash");

-- CreateIndex
CREATE INDEX "quick_connect_sessions_jellyfinUserId_idx" ON "quick_connect_sessions"("jellyfinUserId");
