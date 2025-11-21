## **Database Relationships Explained**

### **Checksums Table (One-to-Many)**

A single DRS object can have **multiple checksums** because:

```sql
-- Example: One file with multiple hash types
drs_object_id: "sample123"
├── sha-256: "e3b0c44298fc1c149afbf4c8996fb924..."
├── md5: "d41d8cd98f00b204e9800998ecf8427e"
└── sha-1: "adc83b19e793491b1c6ea0fd8b46cd9f32e592fc"
```

**Why multiple checksums?**
- **Different algorithms** - SHA-256 for security, MD5 for legacy compatibility
- **Client requirements** - Some tools only support specific hash types
- **Integrity verification** - Multiple checksums provide stronger validation
- **DRS spec compliance** - OpenAPI allows array of checksums

### **Access Methods Table (One-to-Many)**

A single DRS object can have **multiple access methods** because:

```sql
-- Example: One file accessible via multiple methods
drs_object_id: "sample123"
├── s3://my-bucket/data/sample.bam (AWS S3)
├── https://cdn.example.com/sample.bam (Direct HTTPS)
└── gs://my-gcs-bucket/sample.bam (Google Cloud Storage)
```

**Why multiple access methods?**
- **Multi-cloud deployment** - Same file in AWS + GCP for redundancy
- **Geographic distribution** - Closer access for global users
- **Client capabilities** - Some clients prefer S3, others need HTTPS
- **Failover handling** - If S3 is down, try HTTPS
- **Cost optimization** - Different pricing for different access patterns
- **Authentication flexibility** - Public HTTPS + private S3 with credentials

### **Normalized Design Benefits**

```
drs_objects (1) ←→ (many) drs_checksums
drs_objects (1) ←→ (many) drs_access_methods
```

- **Flexible querying** - Find objects by hash type or access method
- **Storage efficiency** - No JSON arrays or repeated data
- **Extensibility** - Easy to add new hash types or access methods
- **Performance** - Can index and join efficiently

This design matches the **DRS OpenAPI spec** where both `checksums` and `access_methods` are arrays in the JSON response.