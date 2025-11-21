-- Initial DRS database schema
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- Core DRS objects table
CREATE TABLE drs_objects (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    self_uri VARCHAR(255) NOT NULL,
    name VARCHAR(255),
    description TEXT,
    size BIGINT NOT NULL,
    mime_type VARCHAR(255),
    version VARCHAR,
    created_time TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_time TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    aliases TEXT[], -- PostgreSQL array
    
    -- Storage backend info
    storage_backend VARCHAR NOT NULL, -- 's3', 'filesystem', etc.
    storage_path VARCHAR NOT NULL     -- backend-specific path
);

-- Checksums (one-to-many)
CREATE TABLE drs_checksums (
    drs_object_id UUID REFERENCES drs_objects(id) ON DELETE CASCADE,
    hash_type VARCHAR(255) NOT NULL,       -- 'sha-256', 'md5', etc.
    checksum VARCHAR NOT NULL,
    PRIMARY KEY (drs_object_id, hash_type)
);

-- Access methods (one-to-many)  
CREATE TABLE drs_access_methods (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    drs_object_id UUID REFERENCES drs_objects(id) ON DELETE CASCADE,
    access_type VARCHAR NOT NULL,     -- 's3', 'https', etc.
    access_id VARCHAR,                -- for signed URLs
    direct_url VARCHAR,               -- for direct access
    region VARCHAR,
    cloud VARCHAR,
    available BOOLEAN DEFAULT true
);

-- Indexes for performance
CREATE INDEX idx_drs_objects_created_time ON drs_objects(created_time);
CREATE INDEX idx_drs_objects_size ON drs_objects(size);
CREATE INDEX idx_drs_checksums_object_id ON drs_checksums(drs_object_id);
CREATE INDEX idx_drs_access_methods_object_id ON drs_access_methods(drs_object_id);