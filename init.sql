
CREATE TABLE IF NOT EXISTS public.url
(
    id character varying(5) COLLATE pg_catalog."default" NOT NULL,
    original_url text COLLATE pg_catalog."default" NOT NULL,
    short_code text COLLATE pg_catalog."default" NOT NULL,
    visits integer NOT NULL DEFAULT 0,
    CONSTRAINT url_pkey PRIMARY KEY (id, short_code)
)