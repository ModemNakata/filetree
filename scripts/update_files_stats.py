import os
import json
import psycopg2
from dotenv import load_dotenv

def update_files_stats():
    # Load environment variables
    load_dotenv(os.path.join(os.path.dirname(__file__), '../.env'))

    # Get database URL from environment
    database_url = os.getenv("DATABASE_URL")
    if not database_url:
        # Fallback to default URL similar to sync_stats.py
        print("Warning: DATABASE_URL not found in .env file. Using default.")

    conn = None
    try:
        # Connect to the PostgreSQL database
        conn = psycopg2.connect(database_url)
        cur = conn.cursor()

        # Fetch all files records that have the 'files' JSONB field
        cur.execute("SELECT id, files FROM files;")
        files_records = cur.fetchall()

        updated_count = 0

        for record in files_records:
            file_id = record[0]
            files_json = record[1]

            files_count = 0
            total_size = 0

            # Calculate files count and total size from the JSONB field
            if files_json:
                # files_json should be a list of file objects
                for file_detail in files_json:
                    files_count += 1
                    # Get the size from the file detail object, default to 0 if not present
                    total_size += file_detail.get('size', 0)

            # Update the specific file record with calculated values
            cur.execute(
                """
                UPDATE files
                SET files_count = %s, total_size = %s
                WHERE id = %s;
                """,
                (files_count, total_size, file_id)
            )

            updated_count += 1

        conn.commit()

        print(f"Successfully updated {updated_count} file records with calculated stats!")

        # Show a summary
        cur.execute("SELECT SUM(files_count), SUM(total_size) FROM files;")
        summary = cur.fetchone()
        total_files_count = summary[0] or 0
        total_size_all = summary[1] or 0

        print(f"Total files across all records: {total_files_count}")
        print(f"Total size across all records: {total_size_all} bytes")

    except psycopg2.Error as e:
        print(f"Database error: {e}")
        if conn:
            conn.rollback()
    except Exception as e:
        print(f"An unexpected error occurred: {e}")
    finally:
        if conn:
            cur.close()
            conn.close()

if __name__ == "__main__":
    update_files_stats()
